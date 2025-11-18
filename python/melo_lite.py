#!/usr/bin/env python3
"""
Kemosabe TTS Lite - MeloTTS Bridge
Simple Python wrapper for MeloTTS synthesis
"""

import argparse
import sys
import struct
import numpy as np
from pathlib import Path

try:
    import torch
    from melo.api import TTS
    import soundfile as sf
except ImportError as e:
    print(f"Error: Missing required package: {e}", file=sys.stderr)
    print("Please install: pip install torch melo-tts soundfile", file=sys.stderr)
    sys.exit(1)


class MeloLite:
    """Lightweight MeloTTS wrapper for single-voice synthesis"""

    def __init__(self, model_path=None, device='cpu'):
        """
        Initialize MeloTTS engine

        Args:
            model_path: Path to model directory (optional)
            device: 'cpu' or 'cuda'
        """
        self.device = device
        self.sample_rate = 16000

        # Set CPU threads for optimal performance
        if device == 'cpu':
            torch.set_num_threads(4)

        try:
            # Initialize TTS model
            # For MeloTTS, we use the EN-US model
            self.model = TTS(language='EN', device=device)
            self.speaker_ids = self.model.hps.data.spk2id
            # Use the first available speaker (neutral voice)
            self.default_speaker = list(self.speaker_ids.keys())[0] if self.speaker_ids else 'EN-US'

        except Exception as e:
            print(f"Error initializing TTS model: {e}", file=sys.stderr)
            raise

    def synthesize(self, text, speed=1.0):
        """
        Synthesize speech from text

        Args:
            text: Input text to synthesize
            speed: Speech speed (0.5 - 2.0)

        Returns:
            numpy array of audio samples (float32, 16kHz mono)
        """
        try:
            # Generate speech
            output_path = Path('/tmp/melo_temp.wav')
            self.model.tts_to_file(
                text=text,
                speaker_id=self.default_speaker,
                output_path=str(output_path),
                speed=speed
            )

            # Load the generated audio
            audio, sr = sf.read(str(output_path))

            # Ensure 16kHz sample rate
            if sr != self.sample_rate:
                import librosa
                audio = librosa.resample(audio, orig_sr=sr, target_sr=self.sample_rate)

            # Ensure float32 mono
            if len(audio.shape) > 1:
                audio = audio.mean(axis=1)

            audio = audio.astype(np.float32)

            # Clean up temp file
            output_path.unlink(missing_ok=True)

            return audio

        except Exception as e:
            print(f"Error during synthesis: {e}", file=sys.stderr)
            raise

    def save_to_file(self, text, output_path, speed=1.0):
        """
        Synthesize speech and save to file

        Args:
            text: Input text
            output_path: Output WAV file path
            speed: Speech speed
        """
        try:
            self.model.tts_to_file(
                text=text,
                speaker_id=self.default_speaker,
                output_path=output_path,
                speed=speed
            )
        except Exception as e:
            print(f"Error saving to file: {e}", file=sys.stderr)
            raise


def main():
    parser = argparse.ArgumentParser(description='Kemosabe TTS Lite - MeloTTS Bridge')
    parser.add_argument('--text', type=str, help='Text to synthesize')
    parser.add_argument('--speed', type=float, default=1.0, help='Speech speed (0.5 - 2.0)')
    parser.add_argument('--output', type=str, help='Output WAV file path')
    parser.add_argument('--output-format', type=str, choices=['wav', 'raw'], default='wav',
                        help='Output format (wav or raw binary)')
    parser.add_argument('--test', action='store_true', help='Test mode - just verify imports')
    parser.add_argument('--device', type=str, default='cpu', choices=['cpu', 'cuda'],
                        help='Device to use for inference')

    args = parser.parse_args()

    # Test mode - just verify everything works
    if args.test:
        try:
            engine = MeloLite(device=args.device)
            print("OK", file=sys.stderr)
            sys.exit(0)
        except Exception as e:
            print(f"FAIL: {e}", file=sys.stderr)
            sys.exit(1)

    # Validate required arguments
    if not args.text:
        print("Error: --text is required", file=sys.stderr)
        sys.exit(1)

    # Validate speed
    if not (0.5 <= args.speed <= 2.0):
        print("Error: Speed must be between 0.5 and 2.0", file=sys.stderr)
        sys.exit(1)

    try:
        # Initialize engine
        engine = MeloLite(device=args.device)

        # Synthesize speech
        if args.output:
            # Save to file
            engine.save_to_file(args.text, args.output, args.speed)
            print(f"Saved to {args.output}", file=sys.stderr)
        else:
            # Output raw audio data
            audio = engine.synthesize(args.text, args.speed)

            if args.output_format == 'raw':
                # Write raw float32 samples to stdout
                sys.stdout.buffer.write(audio.tobytes())
            else:
                # Write WAV to stdout
                import io
                buf = io.BytesIO()
                sf.write(buf, audio, engine.sample_rate, format='WAV')
                sys.stdout.buffer.write(buf.getvalue())

    except Exception as e:
        print(f"Error: {e}", file=sys.stderr)
        sys.exit(1)


if __name__ == '__main__':
    main()
