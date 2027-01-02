# Voices

The `shuyi-dialogue` skill's voice clips, worked. A game's lines can be
voiced by Qwen3-TTS, which runs as a separate program on the developer's
machine; the clips it writes are the game's own sound files, and nothing
of the model goes into the game.

1. A person installs it once: `shuyi voice setup` names the download
   (about 7 GB) and asks; an agent passes `--yes` only when its brief
   says the person agreed. `doctor`'s `voice-model` line says whether
   it is there.
2. The cast file gives each speaker a voice copied from a sample, with
   the sample's words:

   ```ron
   (voices: {
       ">": (voice: "narrator", settings: (sample: "voice/samples/narrator.wav", sample_text: "The words the sample says.")),
       "guide": (voice: "guide", settings: (sample: "voice/samples/guide.wav", sample_text: "...", language: Some("English"))),
   })
   ```

3. The game's tools implement `voices`: its cast, read with
   `voice::cast_from_source::<VoiceSettings, V>`, and its plan,
   `voice::plan::plan(...)` over the scenes to voice:

   ```rust
   fn voices(&self) -> Result<GameVoices, String> {
       Ok(GameVoices::from_plan("voice/en", "voice.ron", &cast, &plan))
   }
   ```

4. `voice make` (or the MCP tool `voice`) makes every clip whose words,
   direction or voice changed, removes the clips no line wants, and
   writes `voice/en/voice.ron`, the manifest the game plays from. A
   second run makes none. `--only <line id>` makes one line again, for
   a bad take. A clip takes seconds on a graphics card, minutes
   without.

## Voices in several languages

Ship a folder for each language, `voice/en` and `voice/fr`, each with its
own `voice.ron`, and answer `GameData::voice_lang` with the one to play:

```rust
fn voice_lang(&self, settings: &Settings<Prefs>, shown: &LangCode) -> Option<LangCode> {
    Some(shown.clone()) // or from a setting of the game's own
}
```

The engine asks each frame. A changed answer stops the voice, and the next
line plays from the new folder; a screen that keeps clips loaded calls
`ctx.keep_voices` again. `pt-BR` falls back to `pt`, never to the source
language: with no folder the lines are silent and `ctx.has_voices()` is
false. `GameData::voices` gets the new manifest, so it checks the clips
against that language's words. Left out, the one folder of
`VoiceFiles::lang` plays. In a test, `h.set_voice_manifest(Some(&text))`
hands a manifest over.

## When it fails

`voice make` answers `SH1003` when Qwen3-TTS isn't installed (ask the
person to run `shuyi voice setup`) or the voice program failed on a
clip: the error ends with what it said, and the clips before it are
kept. `SH3004` names a sample that isn't there.
