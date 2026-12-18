<script lang="ts">
  import { pushToast } from '../lib/errors';
  import { daemonStatus, showVfoKeypad, tuneRadio } from '../lib/stores';
  import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';

  let digitBuffer = '';

  const KEYPAD_KEYS: string[] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '0', '00'];
  const QUICK_FREQS: Array<{ label: string; mhz: string; mode: string; bwHz: number }> = [
    { label: 'FM 100.1', mhz: '100.100', mode: 'FM', bwHz: 200_000 },
    { label: '2m 146.52', mhz: '146.520', mode: 'NFM', bwHz: 12_500 },
    { label: 'WX 162.55', mhz: '162.550', mode: 'NFM', bwHz: 16_000 },
    { label: '20m 14.074', mhz: '14.074', mode: 'FT8', bwHz: 3_000 },
  ];

  function pressDigit(token: string): void {
    if (token === '.' && digitBuffer.includes('.')) {
      return;
    }
    if (digitBuffer.length >= 12) {
      return;
    }
    digitBuffer = `${digitBuffer}${token}`;
  }

  function backspaceDigit(): void {
    digitBuffer = digitBuffer.slice(0, -1);
  }

  function clearDigits(): void {
    digitBuffer = '';
  }

  function applyUnits(multiplierHz: number): void {
    const val = Number(digitBuffer);
    if (!Number.isFinite(val) || val <= 0) {
      pushToast('warn', 'Enter a positive frequency using the keypad first.');
      return;
    }
    const nextHz = Math.round(val * multiplierHz);
    void tuneRadio(nextHz);
    pushToast('info', `Tuned ${formatFrequencyHz(nextHz)}`);
    digitBuffer = '';
    showVfoKeypad.set(false);
  }

  function applyQuickChip(mhzText: string, mode: string, bwHz: number): void {
    const nextHz = Math.round(Number(mhzText) * 1_000_000);
    void tuneRadio(nextHz, mode, bwHz);
    pushToast('info', `Tuned ${formatFrequencyHz(nextHz)} (${mode})`);
    digitBuffer = '';
    showVfoKeypad.set(false);
  }
</script>

{#if $showVfoKeypad}
  <div class="modal-backdrop ui-focus-scrim" role="dialog" aria-modal="true" aria-label="Touch and Controller VFO Keypad">
    <div class="modal-panel ui-mask-reveal stack keypad-modal" data-testid="keypad.modal">
      <div class="row-wrap" style="justify-content: space-between;">
        <h2 style="margin: 0;">Direct VFO Keypad</h2>
        <button
          type="button"
          data-testid="keypad.close"
          aria-label="Close direct VFO keypad"
          title={TOOLTIPS.closeModal}
          on:click={() => showVfoKeypad.set(false)}
        >
          Close
        </button>
      </div>

      <div class="panel-elevated stack" style="gap: 0.2rem;">
        <span class="muted-text">Current: {formatFrequencyHz($daemonStatus.center_hz)} ({$daemonStatus.mode})</span>
        <div class="mono keypad-readout" data-testid="keypad.display">
          {digitBuffer || '0.000'}
        </div>
      </div>

      <div class="keypad-grid" data-testid="keypad.grid">
        {#each KEYPAD_KEYS as keyToken (keyToken)}
          <button
            type="button"
            class="keypad-btn"
            data-testid="keypad.digit_btn"
            data-item={keyToken === '.' ? 'dot' : keyToken}
            aria-label={`Enter keypad digit ${keyToken}`}
            title={`Key ${keyToken}`}
            on:click={() => pressDigit(keyToken)}
          >
            {keyToken}
          </button>
        {/each}
      </div>

      <div class="row-wrap" style="justify-content: space-between;">
        <button
          type="button"
          data-testid="keypad.backspace"
          aria-label="Delete last keypad digit"
          title={TOOLTIPS.keypadBackspace}
          on:click={backspaceDigit}
        >
          Del
        </button>
        <button
          type="button"
          data-testid="keypad.clear"
          aria-label="Clear keypad entry"
          title={TOOLTIPS.keypadClear}
          on:click={clearDigits}
        >
          CLR
        </button>
        <button
          type="button"
          class="btn-primary"
          data-testid="keypad.apply_khz"
          aria-label="Apply entered frequency in kilohertz"
          title={TOOLTIPS.keypadSetKhz}
          on:click={() => applyUnits(1_000)}
        >
          Set kHz
        </button>
        <button
          type="button"
          class="btn-primary"
          data-testid="keypad.apply_mhz"
          aria-label="Apply entered frequency in megahertz"
          title={TOOLTIPS.keypadSetMhz}
          on:click={() => applyUnits(1_000_000)}
        >
          Set MHz
        </button>
      </div>

      <div class="stack" style="gap: 0.35rem;">
        <span class="field-label">One-Tap Quick Frequencies</span>
        <div class="row-wrap">
          {#each QUICK_FREQS as chip (chip.mhz)}
            <button
              type="button"
              data-testid="keypad.chip_btn"
              data-item={chip.mhz}
              aria-label={`Tune directly to ${chip.label}`}
              title={`Tune ${chip.label}`}
              on:click={() => applyQuickChip(chip.mhz, chip.mode, chip.bwHz)}
            >
              {chip.label}
            </button>
          {/each}
        </div>
      </div>
    </div>
  </div>
{/if}
