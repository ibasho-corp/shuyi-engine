#Requires -Version 5.1
<#
.SYNOPSIS
    Turns SonarQube Cloud's overall issue backlog into batched GitHub issues.

.DESCRIPTION
    Reads the SonarCloud web API, drops findings that policy.jsonc marks as accepted,
    groups what is left into coherent batches, and syncs each batch to one GitHub issue
    labelled 'sonar'. See docs/adr/0017-sonar-backlog-becomes-batched-github-issues.md and the
    README beside this file.

    Copied from the game repository's tools/sonar-triage (game ADR-0071; ticket 2007).

    Reads are anonymous: the project is public. SONAR_TOKEN is used only when present, and
    is required only by -PushResolutions.

    Nothing is written to GitHub unless -Apply is passed.
#>
[CmdletBinding()]
param(
    # Create, edit and close GitHub issues. Without this the script only reports.
    [switch]$Apply,

    # Also transition policy-accepted findings to Won't Fix in SonarCloud. Prompts first.
    [switch]$PushResolutions,

    [string]$ProjectKey = 'ibasho-corp_shuyi-engine',
    [string]$Organization = 'ibasho-corp',
    [string]$HostUrl = 'https://sonarcloud.io',
    # Resolved below: $PSScriptRoot is not bound yet while 5.1 binds parameters.
    [string]$PolicyPath,

    # A rule found in at least this many distinct files becomes one rule-wide batch.
    [int]$RuleBatchMinFiles = 3,

    # A file left with fewer than this many findings rolls up into its area's long-tail batch.
    [int]$FileBatchMin = 2,

    # No issue lists more findings than this. A bigger batch becomes a parent issue with one
    # sub-issue per part, so each fix session gets a batch it can finish (ADR-0017).
    [int]$MaxFindingsPerIssue = 25,

    # No issue body is longer than this, counted in UTF-8 bytes: GitHub refuses a body past
    # 65,536 characters, and a character is never fewer bytes than one. A batch kept whole
    # can pass it (ticket 3586), so its table is cut to fit. Lower it only to try a cut.
    [ValidateRange(4096, 65536)]
    [int]$MaxBodyLength = 60000,

    # Also writes each issue's body to a file in this folder, one per batch, to read a dry run's.
    [string]$BodyDirectory,

    [string]$Label = 'sonar'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# Runs under pwsh 7 in CI and Windows PowerShell 5.1 on the dev box, so nothing here may
# use 6+ only syntax. 5.1 still negotiates TLS 1.0 by default, which sonarcloud.io refuses.
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

if (-not $PolicyPath) { $PolicyPath = Join-Path $PSScriptRoot 'policy.jsonc' }

$MarkerPrefix = 'sonar-triage:v1 key='

# ---------------------------------------------------------------- small helpers

# StrictMode makes a missing property a terminating error, and the Sonar API omits properties
# rather than nulling them (line is absent on file-level issues, for example).
function Get-Prop {
    param($Object, [string]$Name, $Default = $null)
    if ($null -eq $Object) { return $Default }
    $property = $Object.PSObject.Properties[$Name]
    if ($null -eq $property -or $null -eq $property.Value) { return $Default }
    return $property.Value
}

# JSON with comments. A naive regex would corrupt any reason containing '//', and policy
# reasons cite URLs, so string literals are matched as tokens of their own and kept whole.
# An unterminated string or block comment runs to the end of the text.
function Remove-JsonComment {
    param([string]$Text)
    $tokens = '"(?:[^"\\]|\\[\s\S])*(?:"|\z)|//[^\n]*|/\*[\s\S]*?(?:\*/|\z)'
    return [regex]::Replace($Text, $tokens, [System.Text.RegularExpressions.MatchEvaluator]{
            param($Match)
            if ($Match.Value.StartsWith('"')) { return $Match.Value }
            return ''
        })
}

# Glob semantics: '**' crosses directory separators, '*' and '?' do not. A '**/' prefix
# also matches zero directories. Tokens are matched longest first, so '***' is '**' then '*'.
function ConvertTo-GlobRegex {
    param([string]$Glob)
    $regexFor = @{ '**/' = '(?:.*/)?'; '**' = '.*'; '*' = '[^/]*'; '?' = '[^/]' }
    $body = [regex]::Replace($Glob, '\*\*/|\*\*|[*?]|[^*?]+', [System.Text.RegularExpressions.MatchEvaluator]{
            param($Match)
            if ($regexFor.ContainsKey($Match.Value)) { return $regexFor[$Match.Value] }
            return [regex]::Escape($Match.Value)
        })
    return [regex]::new("^$body`$", 'IgnoreCase')
}

# GitHub reads a bare '@word' as a mention of that user (AGENTS.md rule 11), so one inside a Sonar
# message is put in backticks.
function Protect-Mention {
    param([string]$Text)
    return [regex]::Replace($Text, '(?<![\w`])@([\w-]+)', '`@$1`')
}

function Invoke-SonarApi {
    param([string]$Path, [hashtable]$Query = @{}, [string]$Method = 'Get')
    $pairs = foreach ($k in $Query.Keys) { "$k=$([uri]::EscapeDataString([string]$Query[$k]))" }
    $uri = "$HostUrl$Path"
    if ($pairs) { $uri += '?' + ($pairs -join '&') }
    $headers = @{}
    if ($env:SONAR_TOKEN) {
        $basic = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes("$($env:SONAR_TOKEN):"))
        $headers['Authorization'] = "Basic $basic"
    }
    # -MaximumRetryCount is pwsh-only, so the retry is explicit.
    for ($attempt = 1; ; $attempt++) {
        try { return Invoke-RestMethod -Uri $uri -Headers $headers -Method $Method -UseBasicParsing }
        catch {
            if ($attempt -ge 3) { throw }
            Write-Warning "$Path failed (attempt $attempt): $($_.Exception.Message); retrying"
            Start-Sleep -Seconds (3 * $attempt)
        }
    }
}

function Invoke-Gh {
    param([string[]]$Arguments)
    $output = & gh @Arguments 2>&1
    if ($LASTEXITCODE -ne 0) { throw "gh $($Arguments -join ' ') failed: $output" }
    return $output
}

# ---------------------------------------------------------------- fetch

function Get-SonarIssue {
    $all = [System.Collections.Generic.List[object]]::new()
    $page = 1
    while ($true) {
        $response = Invoke-SonarApi -Path '/api/issues/search' -Query @{
            componentKeys = $ProjectKey; resolved = 'false'; ps = 500; p = $page
        }
        foreach ($issue in $response.issues) { $all.Add($issue) }
        $total = [int](Get-Prop $response 'total' 0)
        # The API refuses p*ps beyond 10000; stop there rather than erroring out.
        if ($all.Count -ge $total -or @($response.issues).Count -eq 0 -or $page * 500 -ge 10000) { break }
        $page++
    }
    return $all
}

function Get-SonarHotspot {
    $response = Invoke-SonarApi -Path '/api/hotspots/search' -Query @{
        projectKey = $ProjectKey; status = 'TO_REVIEW'; ps = 500
    }
    return @(Get-Prop $response 'hotspots' @())
}

$script:RuleCache = @{}
function Get-RuleMetadata {
    param([string]$RuleKey)
    if ($script:RuleCache.ContainsKey($RuleKey)) { return $script:RuleCache[$RuleKey] }
    $meta = [pscustomobject]@{ Key = $RuleKey; Name = $RuleKey; Attribute = $null }
    try {
        $response = Invoke-SonarApi -Path '/api/rules/show' -Query @{ key = $RuleKey; organization = $Organization }
        $rule = Get-Prop $response 'rule'
        $meta = [pscustomobject]@{
            Key       = $RuleKey
            Name      = [string](Get-Prop $rule 'name' $RuleKey)
            Attribute = Get-Prop $rule 'cleanCodeAttribute'
        }
    }
    catch {
        Write-Warning "rule metadata unavailable for $RuleKey ($($_.Exception.Message)); using the key as the name"
    }
    $script:RuleCache[$RuleKey] = $meta
    return $meta
}

# ---------------------------------------------------------------- normalise and policy

function ConvertTo-Finding {
    param($Issue, [switch]$IsHotspot)
    $component = [string](Get-Prop $Issue 'component' '')
    $path = if ($component.StartsWith("${ProjectKey}:")) { $component.Substring($ProjectKey.Length + 1) } else { '' }
    $rule = if ($IsHotspot) { 'securityhotspot:' + [string](Get-Prop $Issue 'securityCategory' 'review') }
    else { [string](Get-Prop $Issue 'rule' 'unknown') }

    $severity = 'MEDIUM'
    $impacts = Get-Prop $Issue 'impacts'
    if ($impacts -and @($impacts).Count -gt 0) { $severity = [string](Get-Prop @($impacts)[0] 'severity' 'MEDIUM') }
    elseif (Get-Prop $Issue 'vulnerabilityProbability') { $severity = [string](Get-Prop $Issue 'vulnerabilityProbability') }

    $key = [string](Get-Prop $Issue 'key' '')
    $query = if ($IsHotspot) { "id=$ProjectKey&hotspots=$key" } else { "id=$ProjectKey&open=$key&resolved=false" }
    return [pscustomobject]@{
        Key       = $key
        Rule      = $rule
        Path      = $path
        Line      = [int](Get-Prop $Issue 'line' 0)
        Message   = ([string](Get-Prop $Issue 'message' '')) -replace '\s+', ' '
        Severity  = $severity
        Area      = if ($path) { ($path -split '/')[0] } else { 'project' }
        Permalink = "$HostUrl/project/issues?$query"
    }
}

function Import-Policy {
    if (-not (Test-Path -LiteralPath $PolicyPath)) {
        Write-Warning "no policy file at $PolicyPath; every finding will be batched"
        return @()
    }
    $parsed = (Remove-JsonComment (Get-Content -LiteralPath $PolicyPath -Raw)) | ConvertFrom-Json
    $entries = @(Get-Prop $parsed 'rules' @())
    $index = 0
    foreach ($entry in $entries) {
        $index++
        $rule = Get-Prop $entry 'rule'
        if (-not $rule) { throw "policy.jsonc entry #$index has no 'rule'" }
        $verdict = [string](Get-Prop $entry 'verdict' 'fix')
        if ($verdict -notin @('fix', 'accept', 'defer')) {
            throw "policy.jsonc entry for $rule has verdict '$verdict'; expected fix, accept or defer"
        }
        # A suppression without a stated reason is how a backlog quietly rots.
        if ($verdict -ne 'fix' -and -not ([string](Get-Prop $entry 'reason' '')).Trim()) {
            throw "policy.jsonc entry for $rule has verdict '$verdict' but no reason"
        }
        # A rule whose fix is one token or one line per finding stays one batch, however many
        # findings (ticket 3554): split, it made three PRs and two racing agents for one rule.
        $split = Get-Prop $entry 'split' $true
        if ($split -isnot [bool]) { throw "policy.jsonc entry for $rule has split '$split'; expected true or false" }
        if (-not $split -and -not ([string](Get-Prop $entry 'reason' '')).Trim()) {
            throw "policy.jsonc entry for $rule has split false but no reason"
        }
        # Read before Split is added: property names don't tell case apart.
        $entry | Add-Member -NotePropertyName HasSplit -NotePropertyValue ($null -ne (Get-Prop $entry 'split')) -Force
        $entry | Add-Member -NotePropertyName Split -NotePropertyValue $split -Force
        $entry | Add-Member -NotePropertyName HasVerdict -NotePropertyValue ($null -ne (Get-Prop $entry 'verdict')) -Force
        $entry | Add-Member -NotePropertyName Verdict -NotePropertyValue $verdict -Force
        $entry | Add-Member -NotePropertyName PathRegexes -NotePropertyValue @(
            foreach ($glob in @(Get-Prop $entry 'paths' @())) { ConvertTo-GlobRegex $glob }
        ) -Force
    }
    return $entries
}

# An entry applies when the rule matches, any of its path globs matches (or it has none),
# and its message regex matches (or it has none).
function Test-PolicyEntry {
    param($Entry, $Finding)
    if ($Entry.rule -ne $Finding.Rule) { return $false }
    $regexes = @($Entry.PathRegexes)
    if ($regexes.Count -gt 0 -and -not @($regexes | Where-Object { $_.IsMatch($Finding.Path) })) { return $false }
    $messagePattern = [string](Get-Prop $Entry 'message' '')
    return (-not $messagePattern) -or ($Finding.Message -match $messagePattern)
}

function Get-PolicyVerdict {
    param($Finding, $Policy)
    foreach ($entry in $Policy) {
        # An entry that only says how to batch (split, no verdict) decides no verdict, so it
        # never hides a later accept or defer for the same rule (ticket 3554).
        # An entry with neither (paths only) is a fix, as it always was.
        if ($entry.HasSplit -and -not $entry.HasVerdict) { continue }
        if (Test-PolicyEntry $entry $Finding) { return $entry }
    }
    return $null
}

# ---------------------------------------------------------------- batching

function Format-Count {
    param([int]$Count, [string]$Noun)
    return "$Count $Noun" + $(if ($Count -eq 1) { '' } else { 's' })
}

function Group-Finding {
    param([object[]]$Findings, [string[]]$WholeRules = @())
    $batches = [System.Collections.Generic.List[object]]::new()

    # A rule spread across several files is one decision, so it becomes one batch and one PR.
    # So is a rule the policy keeps whole, in however few files: a file batch would split.
    foreach ($group in ($Findings | Group-Object Rule)) {
        $fileCount = @($group.Group | Select-Object -ExpandProperty Path -Unique).Count
        if ($fileCount -ge $RuleBatchMinFiles -or $WholeRules -contains $group.Name) {
            $meta = Get-RuleMetadata $group.Name
            $shortRule = Split-Path -Leaf ($group.Name -replace ':', '/')
            $batches.Add([pscustomobject]@{
                    Key      = "rule:$($group.Name)"
                    Kind     = 'rule'
                    Rule     = $group.Name
                    Title    = "sonar($shortRule): $($meta.Name)"
                    Findings = @($group.Group)
                })
        }
    }

    $claimed = [System.Collections.Generic.HashSet[string]]::new(
        [string[]]@($batches | ForEach-Object { $_.Findings } | ForEach-Object { $_.Key }))
    $leftover = @($Findings | Where-Object { -not $claimed.Contains($_.Key) })

    # Everything else groups by file, except files holding a single finding, which would
    # otherwise produce a queue of near-empty issues; those roll up per top-level area.
    $tail = [System.Collections.Generic.List[object]]::new()
    foreach ($group in ($leftover | Group-Object Path)) {
        if ($group.Count -ge $FileBatchMin) {
            $batches.Add([pscustomobject]@{
                    Key      = "file:$($group.Name)"
                    Kind     = 'file'
                    Rule     = $null
                    Title    = "sonar($($group.Name)): $(Format-Count $group.Count 'finding')"
                    Findings = @($group.Group)
                })
        }
        else { foreach ($finding in $group.Group) { $tail.Add($finding) } }
    }
    foreach ($group in ($tail | Group-Object Area)) {
        $batches.Add([pscustomobject]@{
                Key      = "tail:$($group.Name)"
                Kind     = 'tail'
                Rule     = $null
                Title    = "sonar($($group.Name)): long tail, $(Format-Count $group.Count 'single finding')"
                Findings = @($group.Group)
            })
    }
    # A rule-wide batch of a rule the policy keeps whole is one issue, however many findings.
    return @($batches | ForEach-Object {
            if ($_.Kind -eq 'rule' -and $WholeRules -contains $_.Rule) { $_ } else { Split-Batch $_ }
        })
}

# Directory of every path in common, or the path itself when there is only one.
function Get-CommonScope {
    param([string[]]$Paths)
    if ($Paths.Count -eq 1) { return $Paths[0] }
    $first = $Paths[0] -split '/'
    $depth = $first.Count - 1
    foreach ($path in $Paths) {
        $segments = $path -split '/'
        $i = 0
        while ($i -lt $depth -and $i -lt $segments.Count - 1 -and $segments[$i] -eq $first[$i]) { $i++ }
        $depth = $i
    }
    if ($depth -ge 2) { return ($first[0..($depth - 1)] -join '/') + '/' }
    # Spans projects: name them, since 'tests/' alone says nothing about where to look.
    $projects = @($Paths | ForEach-Object { (@($_ -split '/') | Select-Object -First 2) -join '/' } | Select-Object -Unique)
    if ($projects.Count -le 3) { return $projects -join ', ' }
    return "$($projects[0]) and $($projects.Count - 1) more"
}

# Cuts findings into parts of at most -MaxFindingsPerIssue, following the directory tree so a
# part is a coherent area and a fixed part leaves its neighbours' membership alone. Small
# siblings are packed back together in path order; a single file over the cap is cut by line.
function Get-FindingPart {
    param([object[]]$Findings, [int]$Depth)
    $parts = [System.Collections.Generic.List[object]]::new()
    if ($Findings.Count -le $MaxFindingsPerIssue) {
        $parts.Add([pscustomobject]@{ Findings = $Findings; Chunk = 0 })
        return $parts
    }
    if (@($Findings | Select-Object -ExpandProperty Path -Unique).Count -eq 1) {
        $sorted = @($Findings | Sort-Object Line)
        $chunks = [math]::Ceiling($sorted.Count / $MaxFindingsPerIssue)
        $size = [math]::Ceiling($sorted.Count / $chunks)
        for ($i = 0; $i -lt $chunks; $i++) {
            $parts.Add([pscustomobject]@{ Findings = @($sorted | Select-Object -Skip ($i * $size) -First $size); Chunk = $i + 1 })
        }
        return $parts
    }
    $children = [System.Collections.Generic.List[object]]::new()
    $prefixOf = {
        $segments = $_.Path -split '/'
        $segments[0..[math]::Min($Depth, $segments.Count - 1)] -join '/'
    }
    foreach ($group in ($Findings | Group-Object $prefixOf | Sort-Object Name)) {
        foreach ($child in @(Get-FindingPart @($group.Group) ($Depth + 1))) { $children.Add($child) }
    }
    foreach ($child in $children) {
        $last = if ($parts.Count -gt 0) { $parts[$parts.Count - 1] } else { $null }
        if ($null -ne $last -and $last.Chunk -eq 0 -and $child.Chunk -eq 0 -and
            $last.Findings.Count + $child.Findings.Count -le $MaxFindingsPerIssue) {
            $parts[$parts.Count - 1] = [pscustomobject]@{ Findings = @($last.Findings) + @($child.Findings); Chunk = 0 }
        }
        else { $parts.Add($child) }
    }
    return $parts
}

# A batch within the cap passes through. A bigger one becomes a parent ('umbrella') issue that
# keeps the batch's key, so the issue already filed for it becomes the parent, plus one part
# issue per slice keyed '<parent key>@<first path>[#<chunk>]'.
function Split-Batch {
    param($Batch)
    if ($Batch.Findings.Count -le $MaxFindingsPerIssue) { return $Batch }
    $slices = @(Get-FindingPart @($Batch.Findings | Sort-Object Path, Line) 0)
    $parts = foreach ($slice in $slices) {
        $sorted = @($slice.Findings | Sort-Object Path, Line)
        $scope = Get-CommonScope @($sorted | Select-Object -ExpandProperty Path -Unique)
        $key = "$($Batch.Key)@$($sorted[0].Path)"
        if ($slice.Chunk -gt 0) {
            $key += "#$($slice.Chunk)"
            $scope += " (part $($slice.Chunk))"
        }
        [pscustomobject]@{
            Key       = $key
            Kind      = $Batch.Kind
            Rule      = $Batch.Rule
            Title     = "$($Batch.Title) [$scope, $(Format-Count $sorted.Count 'finding')]"
            Findings  = $sorted
            ParentKey = $Batch.Key
            Scope     = $scope
        }
    }
    return [pscustomobject]@{
        Key      = $Batch.Key
        Kind     = 'umbrella'
        BaseKind = $Batch.Kind
        Rule     = $Batch.Rule
        Title    = $Batch.Title
        Findings = $Batch.Findings
        Parts    = @($parts)
    }
}

# ---------------------------------------------------------------- rendering

$SeverityRank = @{ BLOCKER = 0; HIGH = 1; MEDIUM = 2; LOW = 3; INFO = 4 }

function Get-BatchSeverity {
    param($Batch)
    $ranked = @($Batch.Findings | Sort-Object {
            if ($SeverityRank.ContainsKey($_.Severity)) { $SeverityRank[$_.Severity] } else { 2 }
        })
    return $ranked[0].Severity
}

# The rule's own SonarCloud page exists for every rule key, external ones included.
function Add-RuleLink {
    param($Lines, [string]$Rule)
    $encoded = [uri]::EscapeDataString($Rule)
    $Lines.Add("- In SonarCloud: $HostUrl/project/issues?id=$ProjectKey&rules=$encoded&resolved=false")
    if ($Rule -notlike 'securityhotspot:*') {
        $Lines.Add("- Rule description: $HostUrl/organizations/$Organization/rules?open=$encoded&rule_key=$encoded")
    }
}

# The parent of a split batch. It carries the decision and the part list, never findings:
# the findings live in the sub-issues, where a fix session picks them up.
function Format-UmbrellaBody {
    param($Batch)
    $lines = [System.Collections.Generic.List[string]]::new()
    $lines.Add("<!-- $MarkerPrefix$($Batch.Key) -->")
    $lines.Add('')
    $lines.Add('_Filed by `tools/sonar-triage/sonar-triage.ps1`. Parent of a split batch: see `docs/adr/0017-sonar-backlog-becomes-batched-github-issues.md`._')
    $lines.Add('')
    $fileCount = @($Batch.Findings | Select-Object -ExpandProperty Path -Unique).Count
    $lines.Add('## Goal')
    $lines.Add('')
    if ($Batch.BaseKind -eq 'rule') {
        $meta = Get-RuleMetadata $Batch.Rule
        $lines.Add("Clear every ``$($Batch.Rule)`` finding in the project: _$(Protect-Mention $meta.Name)_.")
    }
    else {
        $lines.Add("Clear the SonarCloud findings batched as ``$($Batch.Key)``.")
    }
    $lines.Add("$($Batch.Findings.Count) findings across $fileCount files: more than one session should take on, so the")
    $lines.Add("work is split into $($Batch.Parts.Count) sub-issues of at most $MaxFindingsPerIssue findings each. One sub-issue, one PR.")
    $lines.Add('')
    if ($Batch.BaseKind -eq 'rule') {
        Add-RuleLink $lines $Batch.Rule
        $lines.Add('')
        $lines.Add('## The decision is rule-wide')
        $lines.Add('')
        $lines.Add('Fix or accept is decided once, here, and every part follows it. The first part to be worked')
        $lines.Add('settles the shape of the fix; later parts copy it. If the rule turns out to be wrong for this')
        $lines.Add('repo, one `tools/sonar-triage/policy.jsonc` entry accepts it and the next triage run closes')
        $lines.Add('every part at once. Record the decision as a comment on this issue so every part session sees it.')
        $lines.Add('')
    }
    $lines.Add('## Parts')
    $lines.Add('')
    $tail = @(
        '',
        '## Acceptance criteria',
        '',
        '1. Every sub-issue is closed.',
        '2. The PR that closes the last open sub-issue also closes this issue.',
        '',
        '## How to fix',
        '',
        'Do not work this issue directly. Point a session at any open sub-issue and say `use the sonar-fix skill`.'
    )
    $rows = @(foreach ($part in $Batch.Parts) {
            $partFiles = @($part.Findings | Select-Object -ExpandProperty Path -Unique).Count
            "| ``$($part.Scope)`` | $($part.Findings.Count) | $partFiles |"
        })
    # Every part is a sub-issue GitHub lists above the body, so a cut table only says how many
    # more there are.
    $budget = $MaxBodyLength - (Get-BodySize (@($lines) + @($tail) -join "`n")) - 2
    $table = @('| Scope | Findings | Files |', '|---|---|---|')
    $size = Get-BodySize ($table -join "`n")
    $listed = 0
    $reserve = 200
    foreach ($row in $rows) {
        $rowSize = (Get-BodySize $row) + 1
        $room = if ($listed -eq $rows.Count - 1) { $budget } else { $budget - $reserve }
        if ($size + $rowSize -gt $room) { break }
        $table += $row
        $size += $rowSize
        $listed++
    }
    foreach ($line in $table) { $lines.Add($line) }
    if ($listed -lt $rows.Count) {
        $lines.Add('')
        $lines.Add("**$(Format-Count ($rows.Count - $listed) 'more part')** left out of this table, to keep the issue under GitHub's size limit. GitHub lists every part above, as a sub-issue.")
    }
    foreach ($line in $tail) { $lines.Add($line) }
    return ($lines -join "`n")
}

function Get-BodySize {
    param([string]$Text)
    return [Text.Encoding]::UTF8.GetByteCount($Text)
}

function Format-FindingLocation {
    param($Finding)
    if ($Finding.Line -gt 0) { return "``$($Finding.Path):$($Finding.Line)``" }
    return "``$($Finding.Path)``"
}

# Whether a SonarCloud search lists every one of the findings, by key, page by page. A list
# the API won't page through to the end (past 10,000) doesn't pass.
function Test-SonarList {
    param([string]$ApiPath, [hashtable]$Query, [object[]]$Findings)
    $missing = [System.Collections.Generic.HashSet[string]]::new([string[]]@($Findings | ForEach-Object { $_.Key }))
    for ($page = 1; $page * 500 -le 10000; $page++) {
        try { $response = Invoke-SonarApi -Path $ApiPath -Query ($Query + @{ ps = 500; p = $page }) }
        catch {
            Write-Warning "could not check a SonarCloud link ($ApiPath): $($_.Exception.Message)"
            return $false
        }
        # @() outside the if: an if unrolls a one-item array into the item.
        $listed = @(if ($ApiPath -like '*hotspots*') { Get-Prop $response 'hotspots' @() } else { Get-Prop $response 'issues' @() })
        foreach ($item in $listed) { $null = $missing.Remove([string](Get-Prop $item 'key' '')) }
        $total = [int](Get-Prop (Get-Prop $response 'paging') 'total' (Get-Prop $response 'total' 0))
        if ($missing.Count -eq 0 -or $listed.Count -eq 0 -or $page * 500 -ge $total) { break }
    }
    return $missing.Count -eq 0
}

function ConvertTo-SonarQuery {
    param([hashtable]$Query)
    return (@($Query.Keys | Sort-Object | ForEach-Object { "&$_=$([uri]::EscapeDataString([string]$Query[$_]))" }) -join '')
}

# SonarCloud pages that list at least the given findings, each checked against the API before it
# is used (ticket 3586): the rule's list for a rule batch, a list filtered by files and rules for a
# file or long-tail batch, and the hotspot list filtered by file for security hotspots, whose
# 'securityhotspot:<category>' rules are this script's labels, not SonarCloud rules. When a
# filtered list doesn't check out, the project's whole list stands in for it.
function Get-CutLink {
    param($Batch, [object[]]$Findings)
    $links = [System.Collections.Generic.List[string]]::new()
    $hotspots = @($Findings | Where-Object { $_.Rule -like 'securityhotspot:*' })
    $issues = @($Findings | Where-Object { $_.Rule -notlike 'securityhotspot:*' })
    if ($issues.Count -gt 0) {
        $candidates = [System.Collections.Generic.List[hashtable]]::new()
        if ($Batch.Rule -and $Batch.Rule -notlike 'securityhotspot:*') { $candidates.Add(@{ rules = $Batch.Rule }) }
        else {
            $candidates.Add(@{
                    files = (@($issues | Select-Object -ExpandProperty Path -Unique | Sort-Object) -join ',')
                    rules = (@($issues | Select-Object -ExpandProperty Rule -Unique | Sort-Object) -join ',')
                })
        }
        $candidates.Add(@{})
        $chosen = $null
        foreach ($query in $candidates) {
            if (Test-SonarList '/api/issues/search' (@{ componentKeys = $ProjectKey; resolved = 'false' } + $query) $issues) { $chosen = $query; break }
        }
        if ($null -eq $chosen) {
            Write-Warning "no SonarCloud issue list checked out for $($Batch.Key); linking the project's whole list"
            $chosen = @{}
        }
        $links.Add("$HostUrl/project/issues?id=$ProjectKey&resolved=false$(ConvertTo-SonarQuery $chosen)")
    }
    if ($hotspots.Count -gt 0) {
        $byFile = @{ files = (@($hotspots | Select-Object -ExpandProperty Path -Unique | Sort-Object) -join ',') }
        $chosen = @{}
        if (Test-SonarList '/api/hotspots/search' (@{ projectKey = $ProjectKey; status = 'TO_REVIEW' } + $byFile) $hotspots) { $chosen = $byFile }
        elseif (-not (Test-SonarList '/api/hotspots/search' @{ projectKey = $ProjectKey; status = 'TO_REVIEW' } $hotspots)) {
            Write-Warning "no SonarCloud hotspot list checked out for $($Batch.Key); linking the project's whole list"
        }
        $links.Add("$HostUrl/project/security_hotspots?id=$ProjectKey$(ConvertTo-SonarQuery $chosen)")
    }
    return $links.ToArray()
}

# The findings' table of an issue, cut to keep the body under -MaxBodyLength (ticket 3586).
# $Budget is what the rest of the body leaves. Past it the table lists as many rows as fit, then
# names each finding left out by file and line, one short line each: a part cut by line shares
# its file and rules with its siblings, so no link alone tells its findings from theirs. If even
# those lines don't fit, it names the first and last left out, how many lie between, and links a
# SonarCloud list that holds them all.
function Format-FindingTable {
    param($Batch, [object[]]$Findings, [int]$Budget)
    $header = @('| Location | Rule | Message | Sonar |', '|---|---|---|---|')
    $rows = @(foreach ($finding in $Findings) {
            $message = Protect-Mention ($finding.Message -replace '\|', '\|')
            "| $(Format-FindingLocation $finding) | ``$($finding.Rule)`` | $message | [open]($($finding.Permalink)) |"
        })
    $full = @($header) + $rows
    if ((Get-BodySize ($full -join "`n")) -le $Budget) { return $full }

    $count = $Findings.Count
    $rowSizes = @($rows | ForEach-Object { (Get-BodySize $_) + 1 })
    $shortLines = @($Findings | ForEach-Object { "- $(Format-FindingLocation $_)" })
    $shortSizes = @($shortLines | ForEach-Object { (Get-BodySize $_) + 1 })
    $headerSize = (Get-BodySize ($header -join "`n")) + 1
    # A SonarCloud list holding every finding of the batch goes with either form of the cut.
    $linkLines = @(Get-CutLink $Batch $Findings | ForEach-Object { "- $_" })
    $cutHead = {
        param([int]$Kept, [string]$Range)
        $left = Format-Count ($count - $Kept) 'more finding'
        $them = if ($count - $Kept -eq 1) { 'it' } else { 'them' }
        @("**$left** left out of this table, to keep the issue under GitHub's size limit$Range. SonarCloud lists $them, among others:", '') + $linkLines
    }
    $tableOf = {
        param([int]$Kept)
        if ($Kept -eq 0) { return @() }
        return @($header) + @($rows[0..($Kept - 1)]) + @('')
    }

    # Each row moved out of the table leaves a short line in its place, so the table keeps the
    # most rows whose short lines still fit beside it.
    $rowsSize = 0
    for ($i = 0; $i -lt $count; $i++) { $rowsSize += $rowSizes[$i] }
    $shortSize = 0
    for ($kept = $count - 1; $kept -ge 0; $kept--) {
        $rowsSize -= $rowSizes[$kept]
        $shortSize += $shortSizes[$kept]
        $tableSize = if ($kept -gt 0) { $headerSize + $rowsSize + 1 } else { 0 }
        $head = @(& $cutHead $kept '') + @('', 'Each one left out, by file and line:', '')
        if ($tableSize + (Get-BodySize ($head -join "`n")) + 1 + $shortSize -le $Budget) {
            return @(& $tableOf $kept) + $head + @($shortLines[$kept..($count - 1)])
        }
    }

    # Not even the short lines fit: the first and last left out, how many between, and the link.
    $rowsSize = 0
    for ($i = 0; $i -lt $count; $i++) { $rowsSize += $rowSizes[$i] }
    for ($kept = $count - 1; $kept -ge 0; $kept--) {
        $rowsSize -= $rowSizes[$kept]
        $left = $count - $kept
        $first = Format-FindingLocation $Findings[$kept]
        $last = Format-FindingLocation $Findings[$count - 1]
        $range = if ($left -eq 1) { ": $first" } elseif ($left -eq 2) { ": $first and $last" }
        else { ": from $first to $last in path and line order, and $(Format-Count ($left - 2) 'more finding') between them" }
        $cut = @(& $cutHead $kept $range)
        $tableSize = if ($kept -gt 0) { $headerSize + $rowsSize + 1 } else { 0 }
        if ($tableSize + (Get-BodySize ($cut -join "`n")) -le $Budget) {
            return @(& $tableOf $kept) + $cut
        }
    }
    # Paths too long to name even two: the count and the link alone.
    return @(& $cutHead 0 '')
}

function Format-IssueBody {
    param($Batch)
    if ($Batch.Kind -eq 'umbrella') { return Format-UmbrellaBody $Batch }
    $parentKey = Get-Prop $Batch 'ParentKey'
    $lines = [System.Collections.Generic.List[string]]::new()
    $lines.Add("<!-- $MarkerPrefix$($Batch.Key) -->")
    $lines.Add('')
    $lines.Add('_Filed by `tools/sonar-triage/sonar-triage.ps1`. This issue is the ticket: see `docs/adr/0017-sonar-backlog-becomes-batched-github-issues.md`._')
    $lines.Add('')

    $fileCount = @($Batch.Findings | Select-Object -ExpandProperty Path -Unique).Count
    $lines.Add('## Goal')
    $lines.Add('')
    if ($parentKey) {
        $lines.Add("One part of the ``$parentKey`` batch, which is too big for one PR. Clear the")
        $lines.Add("$($Batch.Findings.Count) findings below, across $fileCount files under ``$($Batch.Scope)``. The parent issue")
        $lines.Add('(shown by GitHub above this one) holds the rule-wide decision: follow it, and match the shape')
        $lines.Add('of fix that already-merged parts used.')
        $lines.Add('')
        if ($Batch.Rule) { Add-RuleLink $lines $Batch.Rule }
    }
    elseif ($Batch.Kind -eq 'rule') {
        $meta = Get-RuleMetadata $Batch.Rule
        $lines.Add("Clear every ``$($Batch.Rule)`` finding in the project: _$(Protect-Mention $meta.Name)_.")
        $lines.Add("$($Batch.Findings.Count) findings across $fileCount files. One rule, one decision, one PR.")
        $lines.Add('')
        Add-RuleLink $lines $Batch.Rule
    }
    elseif ($Batch.Kind -eq 'file') {
        $lines.Add("Clear all $($Batch.Findings.Count) SonarCloud findings in ``$(@($Batch.Findings)[0].Path)``.")
    }
    elseif ($Batch.Findings.Count -eq 1) {
        $lines.Add("Clear the one SonarCloud finding under ``$(@($Batch.Findings)[0].Area)/``, the only finding in its file.")
    }
    else {
        $area = @($Batch.Findings)[0].Area
        $lines.Add("Clear $($Batch.Findings.Count) one-off SonarCloud findings under ``$area/``, each the only")
        $lines.Add("finding in its file. Grouped so they are one PR rather than $($Batch.Findings.Count).")
    }
    $lines.Add('')

    $lines.Add('## Findings')
    $lines.Add('')

    $tail = [System.Collections.Generic.List[string]]::new()
    $tail.Add('')
    $tail.Add('## Acceptance criteria')
    $tail.Add('')
    $tail.Add('1. Every finding above is either fixed, or added to `tools/sonar-triage/policy.jsonc` with')
    $tail.Add('   `verdict: accept` and a reason citing an ADR or a ticket. A finding that no longer')
    $tail.Add('   reproduces on `HEAD` is called out in the PR body, not silently dropped.')
    $n = 2
    if ($parentKey) {
        $tail.Add("$n. If this is the last open sub-issue of its parent, the PR also closes the parent.")
        $n++
    }
    $tail.Add("$n. All gates in the ``run-gates`` skill pass."); $n++
    $tail.Add("$n. No ``#[allow]``, ``#[expect]`` or ``// NOSONAR``, no coverage exclusion, no gate lowered.")
    $tail.Add('')
    $tail.Add('## How to fix')
    $tail.Add('')
    $tail.Add('Point a session at this issue and say `use the sonar-fix skill`.')

    # The newlines joining the three pieces, and a few bytes of slack for the cut's own sums.
    $budget = $MaxBodyLength - (Get-BodySize ($lines -join "`n")) - (Get-BodySize ($tail -join "`n")) - 16
    $table = Format-FindingTable $Batch @($Batch.Findings | Sort-Object Path, Line) $budget
    foreach ($line in $table) { $lines.Add($line) }
    foreach ($line in $tail) { $lines.Add($line) }
    return ($lines -join "`n")
}

# ---------------------------------------------------------------- GitHub sync

function Write-IssueBodyFile {
    param([string]$Body)
    $file = [System.IO.Path]::GetTempFileName()
    # -Encoding utf8NoBOM is pwsh-only; a BOM would show up in the issue body.
    [System.IO.File]::WriteAllText($file, $Body, [System.Text.UTF8Encoding]::new($false))
    return $file
}

# Open 'sonar' issues keyed by the batch key in their marker comment. Issues without a
# marker were filed by hand and are left alone.
function Get-ExistingIssue {
    $existing = @{}
    $listed = Invoke-Gh @('issue', 'list', '--label', $Label, '--state', 'open',
        '--json', 'number,title,body', '--limit', '300') | ConvertFrom-Json
    foreach ($issue in @($listed)) {
        $body = [string](Get-Prop $issue 'body' '')
        $match = [regex]::Match($body, [regex]::Escape($MarkerPrefix) + '([^\s>]+)')
        if ($match.Success) { $existing[$match.Groups[1].Value] = $issue }
    }
    return $existing
}

# Creates or edits the one issue for a batch. Returns its status ('Created', 'Edited' or
# 'Unchanged') and its number, which is 0 for an issue a dry run would create.
function Sync-BatchIssue {
    param($Batch, $Current)
    $body = Format-IssueBody $Batch
    $size = Get-BodySize $body
    if ($BodyDirectory) {
        # .NET resolves a relative path against the process's folder, not PowerShell's location.
        $folder = (New-Item -ItemType Directory -Force -Path $BodyDirectory).FullName
        # The readable part can repeat ('a_b.rs' and 'a/b.rs'), so a hash of the key follows it.
        $hash = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash(
                [Text.Encoding]::UTF8.GetBytes($Batch.Key))).Replace('-', '').Substring(0, 8).ToLowerInvariant()
        $readable = $Batch.Key -replace '[^A-Za-z0-9.-]', '_'
        # ASCII and 120 characters: a file name stays well under the 255 bytes a folder entry holds.
        if ($readable.Length -gt 120) { $readable = $readable.Substring(0, 120) }
        $name = "$readable-$hash.md"
        [System.IO.File]::WriteAllText((Join-Path $folder $name), $body, [System.Text.UTF8Encoding]::new($false))
    }
    # The cut keeps every body under the bound; this is what fails if it ever doesn't.
    if ($size -gt $MaxBodyLength) { throw "the body of $($Batch.Key) is $size bytes, over -MaxBodyLength $MaxBodyLength" }
    $indent = if (Get-Prop $Batch 'ParentKey') { '    ' } else { '' }
    $cut = [regex]::Match($body, '\*\*(\d+ more (?:finding|part)s?)\*\* left out')
    if ($cut.Success) {
        Write-Host "          $indent(body $size bytes: $($cut.Groups[1].Value) left out of its table)" -ForegroundColor DarkGray
    }
    if ($null -eq $Current) {
        Write-Host "  create  $indent$($Batch.Title)" -ForegroundColor Green
        $severityLabel = 'sonar:' + (Get-BatchSeverity $Batch).ToLowerInvariant()
        $number = 0
        if ($Apply) {
            $url = Invoke-GhWithBodyFile $body @('issue', 'create', '--title', $Batch.Title,
                '--label', $Label, '--label', 'tech-debt', '--label', $severityLabel)
            $match = [regex]::Match(($url -join "`n"), '/issues/(\d+)')
            if (-not $match.Success) { throw "gh issue create printed no issue URL: $url" }
            $number = [int]$match.Groups[1].Value
        }
        return [pscustomobject]@{ Status = 'Created'; Number = $number }
    }
    $number = [int]$Current.number
    $sameBody = (([string](Get-Prop $Current 'body' '')) -replace "`r`n", "`n").TrimEnd() -eq $body.TrimEnd()
    $sameTitle = [string](Get-Prop $Current 'title' '') -eq $Batch.Title
    if ($sameBody -and $sameTitle) { return [pscustomobject]@{ Status = 'Unchanged'; Number = $number } }
    Write-Host "  edit    #$number  $indent$($Batch.Title)" -ForegroundColor Yellow
    if ($Apply) { Invoke-GhWithBodyFile $body @('issue', 'edit', [string]$number, '--title', $Batch.Title) | Out-Null }
    return [pscustomobject]@{ Status = 'Edited'; Number = $number }
}

function Invoke-GhWithBodyFile {
    param([string]$Body, [string[]]$Arguments)
    $file = Write-IssueBodyFile $Body
    try { return Invoke-Gh ($Arguments + @('--body-file', $file)) }
    finally { Remove-Item -LiteralPath $file -Force -ErrorAction SilentlyContinue }
}

# Whether a batch key's scope (its rule, file or area, a part's by its parent's) takes in any of
# the findings.
# A key is matched against each finding's whole scope, then an optional part suffix: a path
# may hold an '@' of its own.
function Test-KeyCoversFinding {
    param([string]$Key, [object[]]$Findings)
    if ($Key -notmatch '^(rule|file|tail):') { return $true }
    foreach ($finding in $Findings) {
        foreach ($scope in @("rule:$($finding.Rule)", "file:$($finding.Path)", "tail:$($finding.Area)")) {
            if ($Key -eq $scope -or $Key.StartsWith("$scope@", [StringComparison]::Ordinal)) { return $true }
        }
    }
    return $false
}

# Closes every marked issue whose batch no longer exists. Returns how many.
function Close-StaleIssue {
    param([hashtable]$Existing, [object[]]$Batches, $Failures, [object[]]$FailedBatches = @())
    $liveKeys = [System.Collections.Generic.HashSet[string]]::new([string[]]@($Batches | ForEach-Object { $_.Key }))
    $closed = 0
    # The findings of every batch whose sync failed: they may have no open issue but a stale one.
    $unsynced = @($FailedBatches | ForEach-Object { $_.Findings })
    foreach ($key in @($Existing.Keys | Where-Object { -not $liveKeys.Contains($_) })) {
        $issue = $Existing[$key]
        $parentKey = ($key -split '@', 2)[0]
        # A stale issue that may hold a finding of a failed batch stays open, whatever its key's
        # kind: a part regrouped into a whole rule, a file batch grown into a rule batch.
        if ($unsynced.Count -gt 0 -and (Test-KeyCoversFinding $key $unsynced)) {
            Write-Host "  keep    #$($issue.number)  $($issue.title) (its batch failed to sync)" -ForegroundColor DarkGray
            continue
        }
        Write-Host "  close   #$($issue.number)  $($issue.title)" -ForegroundColor Cyan
        # A part whose parent batch is still live was regrouped (a policy entry keeps its rule
        # whole, ticket 3554), not fixed: its findings are in the parent's issue now.
        $whole = @($Batches | Where-Object { $_.Key -eq $parentKey -and $_.Kind -ne 'umbrella' })
        $comment = if ($key.Contains('@') -and $whole.Count -gt 0) {
            "Regrouped, not fixed: tools/sonar-triage/policy.jsonc keeps this rule whole, so its findings are in the issue of the batch ``$parentKey`` now. Closed by tools/sonar-triage."
        }
        else { 'SonarCloud no longer reports any finding in this batch. Closed by tools/sonar-triage.' }
        if ($Apply) {
            try { Invoke-Gh @('issue', 'close', [string]$issue.number, '--comment', $comment) | Out-Null }
            catch { Add-SyncFailure $Failures "close #$($issue.number) ($key)" $_; continue }
        }
        $closed++
    }
    return $closed
}

# Records one failed step of the sync and goes on: one batch GitHub refuses doesn't stop the
# others, the links or the closing of stale issues (ticket 3586). The run exits nonzero after.
function Add-SyncFailure {
    param($Failures, [string]$What, $ErrorRecord)
    $message = $ErrorRecord.Exception.Message
    Write-Warning "$What failed: $message"
    $Failures.Add([pscustomobject]@{ What = $What; Error = $message })
}

# Links one part to its parent unless it is already linked. Returns 1 if it linked (or would
# link) the part, 0 if the link already existed.
function Sync-PartLink {
    param([object]$Part, [int]$ParentNumber, [string[]]$CurrentChildren, [int]$ChildNumber)
    if ($ChildNumber -gt 0 -and $CurrentChildren -contains [string]$ChildNumber) { return 0 }
    $parentLabel = if ($ParentNumber -gt 0) { "#$ParentNumber" } else { 'new parent' }
    Write-Host "  link    $($Part.Title) -> $parentLabel" -ForegroundColor Magenta
    if ($Apply) {
        # The sub-issues API takes the issue's database id, not its number.
        $id = ([string](Invoke-Gh @('api', "repos/{owner}/{repo}/issues/$ChildNumber", '--jq', '.id'))).Trim()
        Invoke-Gh @('api', '--method', 'POST', "repos/{owner}/{repo}/issues/$ParentNumber/sub_issues",
            '-F', "sub_issue_id=$id", '-F', 'replace_parent=true') | Out-Null
    }
    return 1
}

# Makes every part a GitHub sub-issue of its parent. Linking is idempotent: existing links are
# read first, so a settled run links nothing. Returns how many links it made (or would make).
function Sync-SubIssue {
    param([object[]]$Batches, [hashtable]$Numbers, $Failures)
    $linked = 0
    foreach ($parent in @($Batches | Where-Object { $_.Kind -eq 'umbrella' })) {
        # A parent or part whose sync failed has no issue to link: its failure is reported already.
        if (-not $Numbers.ContainsKey($parent.Key)) { continue }
        $parentNumber = $Numbers[$parent.Key]
        $current = @()
        if ($parentNumber -gt 0) {
            try {
                $current = @(Invoke-Gh @('api', "repos/{owner}/{repo}/issues/$parentNumber/sub_issues",
                        '--paginate', '--jq', '.[].number') | ForEach-Object { ([string]$_).Trim() })
            }
            catch { Add-SyncFailure $Failures "read the sub-issues of #$parentNumber ($($parent.Key))" $_; continue }
        }
        foreach ($part in $parent.Parts) {
            if (-not $Numbers.ContainsKey($part.Key)) { continue }
            try { $linked += Sync-PartLink $part $parentNumber $current $Numbers[$part.Key] }
            catch { Add-SyncFailure $Failures "link $($part.Key)" $_ }
        }
    }
    return $linked
}

function Sync-GitHubIssue {
    param([object[]]$Batches)
    $existing = Get-ExistingIssue
    $counts = @{ Created = 0; Edited = 0; Unchanged = 0 }
    $numbers = @{}
    $failures = [System.Collections.Generic.List[object]]::new()
    foreach ($batch in $Batches) {
        try {
            $result = Sync-BatchIssue $batch $existing[$batch.Key]
            $counts[$result.Status]++
            $numbers[$batch.Key] = $result.Number
        }
        catch { Add-SyncFailure $failures "sync $($batch.Key)" $_ }
    }
    $failed = @($Batches | Where-Object { -not $numbers.ContainsKey($_.Key) })
    $linked = Sync-SubIssue $Batches $numbers $failures
    $closed = Close-StaleIssue $existing $Batches $failures $failed
    return [pscustomobject]@{
        Created = $counts.Created; Edited = $counts.Edited; Linked = $linked; Closed = $closed; Unchanged = $counts.Unchanged
        Failures = $failures.ToArray()
    }
}

function Initialize-Label {
    $definitions = @(
        @{ Name = $Label; Color = '4c9aff'; Description = 'Filed from the SonarQube Cloud backlog' },
        @{ Name = 'tech-debt'; Color = 'd4c5f9'; Description = 'Quality debt, not a feature or a bug' },
        @{ Name = 'sonar:blocker'; Color = 'b60205'; Description = 'Sonar impact severity: blocker' },
        @{ Name = 'sonar:high'; Color = 'd93f0b'; Description = 'Sonar impact severity: high' },
        @{ Name = 'sonar:medium'; Color = 'fbca04'; Description = 'Sonar impact severity: medium' },
        @{ Name = 'sonar:low'; Color = '0e8a16'; Description = 'Sonar impact severity: low' },
        @{ Name = 'sonar:info'; Color = 'c5def5'; Description = 'Sonar impact severity: info' }
    )
    foreach ($definition in $definitions) {
        Invoke-Gh @('label', 'create', $definition.Name, '--color', $definition.Color,
            '--description', $definition.Description, '--force') | Out-Null
    }
}

function Push-Resolution {
    param([object[]]$Suppressed)
    if ($Suppressed.Count -eq 0) { Write-Host 'Nothing to push: no findings were suppressed by policy.'; return }
    if (-not $env:SONAR_TOKEN) { throw '-PushResolutions needs SONAR_TOKEN with issue-admin rights on the project.' }
    Write-Host ''
    Write-Host "About to mark $($Suppressed.Count) findings Won't Fix in SonarCloud. That changes shared" -ForegroundColor Yellow
    Write-Host 'state everyone with project access sees, and re-running does not undo it.' -ForegroundColor Yellow
    if ((Read-Host 'Type the word apply to continue') -ne 'apply') { Write-Host 'Skipped.'; return }
    foreach ($item in $Suppressed) {
        Invoke-SonarApi -Path '/api/issues/add_comment' -Method Post -Query @{
            issue = $item.Finding.Key
            text  = "Accepted by tools/sonar-triage/policy.jsonc: $($item.Reason)"
        } | Out-Null
        Invoke-SonarApi -Path '/api/issues/do_transition' -Method Post -Query @{
            issue = $item.Finding.Key; transition = 'wontfix'
        } | Out-Null
        Write-Host "  wontfix  $($item.Finding.Rule)  $($item.Finding.Path)"
    }
}

# ---------------------------------------------------------------- main

# Splits every finding into kept (to batch) and suppressed (accepted/deferred by policy).
function Split-FindingByPolicy {
    param([object[]]$All, [object]$Policy)
    $kept = [System.Collections.Generic.List[object]]::new()
    $suppressed = [System.Collections.Generic.List[object]]::new()
    foreach ($finding in $All) {
        $entry = Get-PolicyVerdict $finding $Policy
        if ($null -ne $entry -and $entry.Verdict -ne 'fix') {
            $suppressed.Add([pscustomobject]@{
                    Finding = $finding; Verdict = $entry.Verdict; Reason = [string](Get-Prop $entry 'reason' '')
                })
        }
        else { $kept.Add($finding) }
    }
    return [pscustomobject]@{ Kept = $kept.ToArray(); Suppressed = $suppressed.ToArray() }
}

# Prints the fetched/suppressed/batch counts and one line per batch and suppressed rule.
function Write-TriageSummary {
    param([int]$AllCount, [int]$HotspotCount, [object[]]$TopLevel, [object[]]$Batches, [object[]]$Suppressed)
    Write-Host ''
    Write-Host "fetched $AllCount / suppressed $($Suppressed.Count) / batches $($TopLevel.Count) / issues $($Batches.Count)"
    if ($HotspotCount -gt 0) {
        Write-Host "  (includes $HotspotCount security hotspots awaiting review)" -ForegroundColor Yellow
    }
    Write-Host ''
    foreach ($batch in $Batches) {
        $fileCount = @($batch.Findings | Select-Object -ExpandProperty Path -Unique).Count
        $indent = if (Get-Prop $batch 'ParentKey') { '    ' } else { '' }
        Write-Host ('{0,5} in {1,3}   {2}{3}' -f (Format-Count $batch.Findings.Count 'finding'), (Format-Count $fileCount 'file'), $indent, $batch.Key)
    }
    if ($Suppressed.Count -gt 0) {
        Write-Host ''
        Write-Host 'Suppressed by policy:' -ForegroundColor DarkGray
        foreach ($group in ($Suppressed | Group-Object { $_.Finding.Rule })) {
            Write-Host ('{0,5}  {1}  ({2})' -f $group.Count, $group.Name, @($group.Group)[0].Verdict) -ForegroundColor DarkGray
        }
    }
}

function Invoke-Triage {
    Write-Host "Reading $HostUrl for $ProjectKey ..." -ForegroundColor Cyan
    $issues = @(Get-SonarIssue | ForEach-Object { ConvertTo-Finding $_ })
    $hotspots = @(Get-SonarHotspot | ForEach-Object { ConvertTo-Finding $_ -IsHotspot })
    $all = @($issues) + @($hotspots)

    $policy = Import-Policy
    $split = Split-FindingByPolicy $all $policy

    $wholeRules = @($policy | Where-Object { -not $_.Split } | ForEach-Object { [string]$_.rule })
    $topLevel = @(Group-Finding -Findings $split.Kept -WholeRules $wholeRules | Sort-Object { -$_.Findings.Count })
    # A parent is synced before its parts, so it exists by the time they are linked to it.
    $batches = @(foreach ($batch in $topLevel) {
            $batch
            if ($batch.Kind -eq 'umbrella') { $batch.Parts }
        })

    Write-TriageSummary $all.Count $hotspots.Count $topLevel $batches $split.Suppressed

    Write-Host ''
    if ($Apply) {
        Write-Host 'Syncing GitHub issues.' -ForegroundColor Cyan
        Initialize-Label
    }
    else {
        Write-Host 'Dry run. Nothing is written; pass -Apply to sync GitHub issues.' -ForegroundColor DarkGray
    }
    $result = Sync-GitHubIssue -Batches $batches
    Write-Host ''
    Write-Host "created $($result.Created) / edited $($result.Edited) / linked $($result.Linked) / closed $($result.Closed) / unchanged $($result.Unchanged) / failed $($result.Failures.Count)"

    if ($PushResolutions) { Push-Resolution -Suppressed $split.Suppressed }

    # Every other batch synced; the run still fails, so the weekly workflow shows it (ticket 3586).
    if ($result.Failures.Count -gt 0) {
        Write-Host ''
        Write-Host "$(Format-Count $result.Failures.Count 'step') of the sync failed:" -ForegroundColor Red
        foreach ($failure in $result.Failures) { Write-Host "  $($failure.What): $($failure.Error)" -ForegroundColor Red }
        exit 1
    }
}

# Dot-sourced, the script only defines its functions, so a dry run can feed them findings of
# its own (ticket 3586's completion notes).
if ($MyInvocation.InvocationName -ne '.') { Invoke-Triage }
