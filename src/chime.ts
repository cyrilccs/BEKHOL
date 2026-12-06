// Son doux généré (aucun fichier audio) : une note de cloche qui s'éteint.
export function chime() {
  const ctx = new AudioContext();
  const now = ctx.currentTime;
  for (const [freq, level] of [[660, 0.12], [990, 0.05]] as const) {
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = "sine";
    osc.frequency.value = freq;
    gain.gain.setValueAtTime(0, now);
    gain.gain.linearRampToValueAtTime(level, now + 0.06);
    gain.gain.exponentialRampToValueAtTime(0.0001, now + 2.8);
    osc.connect(gain).connect(ctx.destination);
    osc.start(now);
    osc.stop(now + 3);
  }
  setTimeout(() => ctx.close(), 3200);
}
