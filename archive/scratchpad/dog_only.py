"""Stems for the mouse, shrew and elephant sections, all real recordings at their own speed (no resampling, no time stretch).
watch: ETA/Unitas 6497 pocket-watch movement (YouTube EVL6UF1OREg, "Das Ticken vom ETA 6497 ETA 6498 Unitas").
    18,000 beats per hour by spec = 5 ticks per second = 300 per minute; measured 300.0, tick and tock within 0.0 dB.
lister: Lister D 1.5 hp stationary engine (YouTube oVcHpXilxlw, "Lister 'D' Stationary Engine 1.5hp").
    Measured 391.5 bangs per minute over 42 s; other Lister D films measure 398 to 404.
superrich_inst: Frank Ocean, Super Rich Kids, with the Demucs vocal stem left out (drums, bass, piano as released).
    Measured 60.4 per minute over the whole song; at 108 s every beat is within 1.6 dB on the phone model."""
import numpy as np, soundfile as sf, librosa, os, shutil
D = os.path.dirname(os.path.abspath(__file__)); ST = f'{D}/stems/htdemucs'; SR = 44100

def save(name, y):
    os.makedirs(f'{ST}/{name}', exist_ok=True)
    x = np.stack([y, y], 1).astype(np.float32)
    sf.write(f'{ST}/{name}/drums.wav', x, SR)
    for s in ['bass', 'other', 'vocals']: sf.write(f'{ST}/{name}/{s}.wav', np.zeros_like(x), SR)
    sf.write(f'{D}/stems/in/{name}.wav', x, SR)

y, _ = librosa.load(f'{D}/audio/watch/EVL6UF1OREg.wav', sr=SR); save('watch', y / np.abs(y).max() * 0.9)

y, _ = librosa.load(f'{D}/audio/pant/Nb_SfQSBPww.wav', sr=SR); save('dog', y / np.abs(y).max() * 0.9)
