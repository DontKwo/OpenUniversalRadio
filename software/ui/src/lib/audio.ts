export class WebAudioMonitor {
  private audioCtx: AudioContext | null = null;
  private oscillator: OscillatorNode | null = null;
  private gainNode: GainNode | null = null;
  private enabled = false;
  private squelchDb = -95;

  public isEnabled(): boolean {
    return this.enabled;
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
    const AudioCtxCtor = window.AudioContext;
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
    if (!this.oscillator || !this.gainNode) {
      this.oscillator = this.audioCtx.createOscillator();
      this.gainNode = this.audioCtx.createGain();
      this.oscillator.type = 'sine';
      this.oscillator.frequency.value = 600;
      this.gainNode.gain.value = 0.0;
      this.oscillator.connect(this.gainNode);
      this.gainNode.connect(this.audioCtx.destination);
      this.oscillator.start();
    }
    this.enabled = true;
    return true;
  }

  public updateFromSignal(sMeterDbm: number, mode: string): void {
    if (!this.enabled || !this.audioCtx || !this.gainNode || !this.oscillator) {
      return;
    }
    const nowTime = this.audioCtx.currentTime;
    if (sMeterDbm < this.squelchDb) {
      this.gainNode.gain.setTargetAtTime(0.0, nowTime, 0.04);
      return;
    }
    const strengthNorm = Math.max(0.02, Math.min(0.18, (sMeterDbm - this.squelchDb) / 180));
    const basePitch = mode === 'CW' ? 750 : mode === 'FT8' ? 1200 : 440;
    this.oscillator.frequency.setTargetAtTime(basePitch, nowTime, 0.05);
    this.gainNode.gain.setTargetAtTime(strengthNorm, nowTime, 0.05);
  }

  public stop(): void {
    this.enabled = false;
    if (this.gainNode && this.audioCtx) {
      this.gainNode.gain.setTargetAtTime(0.0, this.audioCtx.currentTime, 0.02);
    }
  }
}

export const webAudioMonitor = new WebAudioMonitor();
