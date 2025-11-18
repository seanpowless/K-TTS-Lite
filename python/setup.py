#!/usr/bin/env python3
"""
Setup script for Kemosabe TTS Lite Python environment
"""

import subprocess
import sys
import os
from pathlib import Path


def run_command(cmd, description):
    """Run a command and handle errors"""
    print(f"\n{description}...")
    try:
        result = subprocess.run(cmd, check=True, capture_output=True, text=True)
        print(f"✓ {description} completed")
        return True
    except subprocess.CalledProcessError as e:
        print(f"✗ {description} failed:")
        print(e.stderr)
        return False


def check_python_version():
    """Check if Python version is compatible"""
    version = sys.version_info
    if version.major < 3 or (version.major == 3 and version.minor < 9):
        print(f"✗ Python 3.9+ required, found {version.major}.{version.minor}")
        return False
    print(f"✓ Python {version.major}.{version.minor}.{version.micro}")
    return True


def create_venv():
    """Create virtual environment"""
    venv_path = Path(__file__).parent / "venv"
    if venv_path.exists():
        print(f"✓ Virtual environment already exists at {venv_path}")
        return True

    return run_command(
        [sys.executable, "-m", "venv", str(venv_path)],
        "Creating virtual environment"
    )


def install_dependencies():
    """Install Python dependencies"""
    venv_path = Path(__file__).parent / "venv"
    pip_path = venv_path / "Scripts" / "pip.exe" if os.name == 'nt' else venv_path / "bin" / "pip"

    requirements_file = Path(__file__).parent / "requirements.txt"

    return run_command(
        [str(pip_path), "install", "-r", str(requirements_file)],
        "Installing dependencies"
    )


def test_installation():
    """Test the installation"""
    venv_path = Path(__file__).parent / "venv"
    python_path = venv_path / "Scripts" / "python.exe" if os.name == 'nt' else venv_path / "bin" / "python"

    script_path = Path(__file__).parent / "melo_lite.py"

    return run_command(
        [str(python_path), str(script_path), "--test"],
        "Testing MeloTTS installation"
    )


def main():
    print("=" * 60)
    print("Kemosabe TTS Lite - Python Environment Setup")
    print("=" * 60)

    # Check Python version
    if not check_python_version():
        sys.exit(1)

    # Create virtual environment
    if not create_venv():
        sys.exit(1)

    # Install dependencies
    if not install_dependencies():
        sys.exit(1)

    # Test installation
    if not test_installation():
        print("\n⚠ Installation completed with warnings")
        print("The TTS engine test failed, but dependencies are installed.")
        print("This is expected if you haven't downloaded the models yet.")
        sys.exit(0)

    print("\n" + "=" * 60)
    print("✓ Setup completed successfully!")
    print("=" * 60)
    print("\nNext steps:")
    print("1. Download MeloTTS models")
    print("2. Run the service with: kemosabe-tts-lite.exe run")


if __name__ == '__main__':
    main()
