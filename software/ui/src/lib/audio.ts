export class WebAudioMonitor {
  private audioCtx: AudioContext | null = null;
  private gainNode: GainNode | null = null;
  private enabled = false;
  private squelchDb = -85;
  private volume = 0.55;
  private nextStartTime = 0;

  public isEnabled(): boolean {
    return this.enabled;
  }

  public getVolume(): number {
    return this.volume;
  }

  public setVolume(nextVol: number): void {
    const clamped = Math.max(0, Math.min(1, nextVol));
    this.volume = clamped;
    if (this.gainNode && this.audioCtx) {
      this.gainNode.gain.setTargetAtTime(this.enabled ? clamped : 0, this.audioCtx.currentTime, 0.02);
    }
  }

  public setSquelchDb(nextSquelchDb: number): void {
    this.squelchDb = nextSquelchDb;
  }

  public toggle(nextEnabled: boolean): boolean {
    if (typeof window === 'undefined') {
      this.enabled = false;
      return false;
    }
    if (!nextEnabled) {
      this.stop();
      return false;
    }
    const AudioCtxCtor =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtxCtor) {
      this.enabled = false;
      return false;
    }
    if (!this.audioCtx) {
      this.audioCtx = new AudioCtxCtor();
    }
    if (this.audioCtx.state === 'suspended') {
      void this.audioCtx.resume();
    }
    if (!this.gainNode) {
      this.gainNode = this.audioCtx.createGain();
      this.gainNode.connect(this.audioCtx.destination);
    }
    this.gainNode.gain.setTargetAtTime(this.volume, this.audioCtx.currentTime, 0.02);
    this.nextStartTime = this.audioCtx.currentTime + 0.04;
    this.enabled = true;
    return true;
  }

  public pushPcm16Base64(b64: string, sMeterDbm: number): void {
    if (!this.enabled || !this.audioCtx || !this.gainNode || !b64) {
      return;
    }
    if (sMeterDbm < this.squelchDb) {
      return;
    }
    const binStr = atob(b64);
    const sampleCount = Math.floor(binStr.length / 2);
    if (sampleCount === 0) {
      return;
    }
    const buf = this.audioCtx.createBuffer(1, sampleCount, 16_000);
    const channel = buf.getChannelData(0);
    for (let idx = 0; idx < sampleCount; idx += 1) {
      const lo = binStr.charCodeAt(idx * 2);
      const hi = binStr.charCodeAt(idx * 2 + 1);
      const raw = (hi << 8) | lo;
      const signed = raw >= 0x8000 ? raw - 0x10000 : raw;
      channel[idx] = signed / 32768;
    }
    const src = this.audioCtx.createBufferSource();
    src.buffer = buf;
    src.connect(this.gainNode);

    const now = this.audioCtx.currentTime;
    if (this.nextStartTime < now || this.nextStartTime > now + 0.35) {
      this.nextStartTime = now + 0.03;
    }
    src.start(this.nextStartTime);
    this.nextStartTime += buf.duration;
  }

  public stop(): void {
    this.enabled = false;
    if (this.gainNode && this.audioCtx) {
      this.gainNode.gain.setTargetAtTime(0.0, this.audioCtx.currentTime, 0.02);
    }
    if (this.audioCtx && this.audioCtx.state === 'running') {
      void this.audioCtx.suspend();
    }
  }
}

export const webAudioMonitor = new WebAudioMonitor();
