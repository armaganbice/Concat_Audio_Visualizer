#!/usr/bin/env python3
import argparse
import os
import subprocess
import sys
import tempfile
import numpy as np
from scipy.io import wavfile
from PIL import Image, ImageDraw
import requests

CONCAT_RPC_URL = os.environ.get("CONCAT_RPC_URL", "http://127.0.0.1:19876/jsonrpc")

COLOR_SCHEMES = {
    "gold_turquoise": ((245, 185, 66), (45, 212, 191)),
    "neon_cyan": ((0, 245, 212), (123, 44, 191)),
    "warm_amber": ((255, 107, 53), (247, 197, 159)),
}

def extract_audio(video_path: str, wav_path: str):
    cmd = [
        "ffmpeg", "-y", "-i", video_path,
        "-vn", "-acodec", "pcm_s16le", "-ar", "44100", "-ac", "1",
        wav_path
    ]
    subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)

def render_visualizer_overlay(
    wav_path: str,
    out_mov_path: str,
    width: int = 1280,
    height: int = 720,
    fps: int = 30,
    num_bars: int = 48,
    style: str = "bars",
    color_scheme: str = "gold_turquoise"
):
    sample_rate, data = wavfile.read(wav_path)
    data = data.astype(np.float32) / 32768.0
    total_samples = len(data)
    duration = total_samples / sample_rate
    total_frames = int(duration * fps)

    c1, c2 = COLOR_SCHEMES.get(color_scheme, COLOR_SCHEMES["gold_turquoise"])

    bar_width = max(4, int((width * 0.6) / num_bars))
    gap = 6
    start_x = (width - (num_bars * (bar_width + gap))) // 2
    base_y = int(height * 0.85)
    cx, cy = width // 2, height // 2
    base_radius = min(width, height) // 6

    ffmpeg_cmd = [
        "ffmpeg", "-y",
        "-f", "rawvideo", "-vcodec", "rawvideo",
        "-s", f"{width}x{height}", "-pix_fmt", "rgba", "-r", str(fps),
        "-i", "-",
        "-c:v", "png", out_mov_path
    ]
    proc = subprocess.Popen(ffmpeg_cmd, stdin=subprocess.PIPE)

    samples_per_frame = sample_rate // fps
    prev_magnitudes = np.zeros(num_bars)

    for frame_idx in range(total_frames):
        start = frame_idx * samples_per_frame
        end = min(start + 2048, total_samples)
        chunk = data[start:end]
        if len(chunk) < 2048:
            chunk = np.pad(chunk, (0, 2048 - len(chunk)))

        windowed = chunk * np.hanning(len(chunk))
        fft_vals = np.abs(np.fft.rfft(windowed))

        freq_bins = np.logspace(np.log10(2), np.log10(len(fft_vals) // 2), num_bars + 1, dtype=int)
        magnitudes = np.zeros(num_bars)
        for i in range(num_bars):
            b_start, b_end = freq_bins[i], max(freq_bins[i] + 1, freq_bins[i + 1])
            magnitudes[i] = np.mean(fft_vals[b_start:b_end])

        magnitudes = np.clip(magnitudes * 0.08, 0, 1.0)
        smoothed = prev_magnitudes * 0.65 + magnitudes * 0.35
        prev_magnitudes = smoothed

        img = Image.new("RGBA", (width, height), (0, 0, 0, 0))
        draw = ImageDraw.Draw(img)

        for i, mag in enumerate(smoothed):
            ratio = i / num_bars
            r = int(c1[0] * (1 - ratio) + c2[0] * ratio)
            g = int(c1[1] * (1 - ratio) + c2[1] * ratio)
            b = int(c1[2] * (1 - ratio) + c2[2] * ratio)

            if style == "radial":
                angle = (2 * np.pi * i) / num_bars - (np.pi / 2)
                bar_len = 15 + mag * 160
                x0 = cx + np.cos(angle) * base_radius
                y0 = cy + np.sin(angle) * base_radius
                x1 = cx + np.cos(angle) * (base_radius + bar_len)
                y1 = cy + np.sin(angle) * (base_radius + bar_len)
                draw.line([x0, y0, x1, y1], fill=(r, g, b, 230), width=max(4, bar_width // 2))
            else:
                bar_h = int(12 + mag * 220)
                x0 = start_x + i * (bar_width + gap)
                x1 = x0 + bar_width
                y0 = base_y - bar_h
                y1 = base_y
                draw.rounded_rectangle([x0, y0, x1, y1], radius=4, fill=(r, g, b, 225))

        proc.stdin.write(img.tobytes())

    proc.stdin.close()
    proc.wait()

def inject_into_concat(overlay_path: str):
    payload = {
        "jsonrpc": "2.0",
        "id": 1,
        "method": "timeline.add_clip",
        "params": {
            "track_index": 1,
            "file_path": os.path.abspath(overlay_path),
            "start_time": 0.0
        }
    }
    try:
        res = requests.post(CONCAT_RPC_URL, json=payload, timeout=3)
        print("Concat zaman çizelgesine eklendi:", res.json())
    except Exception as e:
        print(f"Not: Concat API bağlantısı kurulamadı ({e}).")
        print(f"Üretilen katmanı Concat'a sürükleyip bırakabilirsiniz: {os.path.abspath(overlay_path)}")

def main():
    parser = argparse.ArgumentParser(description="Concat Audio Visualizer Eklentisi")
    parser.add_argument("input_video", help="Girdi video veya ses dosyası")
    parser.add_argument("-o", "--output", default="concat_visualizer_overlay.mov", help="Çıktı MOV dosyası")
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--fps", type=int, default=30)
    parser.add_argument("--bars", type=int, default=48)
    parser.add_argument("--style", choices=["bars", "radial"], default="bars")
    parser.add_argument("--colors", choices=list(COLOR_SCHEMES.keys()), default="gold_turquoise")
    args = parser.parse_args()

    with tempfile.TemporaryDirectory() as tmpdir:
        wav_file = os.path.join(tmpdir, "audio.wav")
        print("[1/3] Ses ayıklanıyor...")
        extract_audio(args.input_video, wav_file)
        print("[2/3] Şeffaf visualizer katmanı işleniyor...")
        render_visualizer_overlay(
            wav_file, args.output,
            width=args.width, height=args.height, fps=args.fps,
            num_bars=args.bars, style=args.style, color_scheme=args.colors
        )
        print("[3/3] Concat zaman çizelgesine aktarılıyor...")
        inject_into_concat(args.output)

if __name__ == "__main__":
    main()
