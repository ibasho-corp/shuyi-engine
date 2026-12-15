"""Shuyi Engine's voice program (ADR-0228), written by `shuyi voice setup`.

`shuyi voice make` runs it once a clip: it reads the clip's request, a JSON
object, on standard input (text, direction, language, sample, sample_text,
out), says the text in the voice of the sample with Qwen3-TTS's base model
(voice cloning), and writes the clip to `out` (its extension, `.ogg`, picks
the format). The base model takes no direction; the direction still makes
the clip again when it changes.
"""

import argparse
import json
import sys

import soundfile
import torch
from qwen_tts import Qwen3TTSModel


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--model", required=True, help="the model's folder")
    args = parser.parse_args()
    request = json.load(sys.stdin)
    cuda = torch.cuda.is_available()
    model = Qwen3TTSModel.from_pretrained(
        args.model,
        device_map="cuda:0" if cuda else "cpu",
        dtype=torch.bfloat16 if cuda else torch.float32,
        attn_implementation="sdpa",
    )
    wavs, rate = model.generate_voice_clone(
        text=request["text"],
        language=request["language"],
        ref_audio=request["sample"],
        ref_text=request["sample_text"],
    )
    soundfile.write(request["out"], wavs[0], rate)


main()
