<script lang="ts">
  import { pushToast } from '../lib/errors';
  import { toggleScreenWakeLock } from '../lib/inputController';
  import { TOOLTIPS } from '../lib/strings';
  import {
    activeInputKind,
    companionLanIps,
    connectedGamepads,
    lastInputSummary,
    showControlsModal,
    wakeLockActive,
  } from '../lib/stores';

  $: currentPort = typeof window !== 'undefined' && window.location.port ? window.location.port : '8080';
  $: defaultOrigin = `${typeof window !== 'undefined' ? window.location.protocol : 'http:'}//${typeof window !== 'undefined' ? window.location.hostname : '127.0.0.1'}:${currentPort}`;
  $: currentOrigin = typeof window !== 'undefined' ? window.location.origin : defaultOrigin;
  $: lanUrls = $companionLanIps.map((ip) => `http://${ip}:${currentPort}`);

  function copyUrl(urlText: string): void {
    if (typeof navigator !== 'undefined' && navigator.clipboard) {
      void navigator.clipboard.writeText(urlText);
      pushToast('info', `Copied URL: ${urlText}`);
    } else {
      pushToast('info', `Open URL on device: ${urlText}`);
    }
  }
</script>

{#if $showControlsModal}
  <div class="modal-backdrop ui-focus-scrim" role="dialog" aria-modal="true" aria-label="Universal Input, Controllers, and Companion Tablets">
    <div class="modal-panel ui-mask-reveal stack" data-testid="controls.modal">
      <div class="row-wrap" style="justify-content: space-between;">
        <h2 style="margin: 0;">Controls, Gamepads &amp; Companion Devices</h2>
        <button
          type="button"
          data-testid="controls.close"
          aria-label="Close controls and companion devices modal"
          title={TOOLTIPS.closeModal}
          on:click={() => showControlsModal.set(false)}
        >
          Close
        </button>
      </div>

      <div class="panel-elevated row-wrap" style="justify-content: space-between;" data-testid="controls.live_status">
        <div class="stack gap-xs">
          <strong>Live Input Status</strong>
          <span class="muted-text">
            Active Mode: <strong class="mono">{$activeInputKind.toUpperCase()}</strong> |
            Last Event: <span class="mono">{$lastInputSummary}</span>
          </span>
          <span class="muted-text">
            Gamepads: {$connectedGamepads.length > 0 ? $connectedGamepads.join(', ') : 'None paired (plug USB or pair Bluetooth controller & press any button)'}
          </span>
        </div>

        <button
          type="button"
          class={$wakeLockActive ? 'btn-active' : ''}
          aria-pressed={$wakeLockActive}
          data-testid="controls.wakelock_btn"
          aria-label="Toggle keep screen awake for tablets and handhelds"
          title={TOOLTIPS.wakeLockToggle}
          on:click={() => toggleScreenWakeLock(!$wakeLockActive)}
        >
          {$wakeLockActive ? 'Screen Awake: ON' : 'Keep Screen Awake'}
        </button>
      </div>

      <div class="panel stack" data-testid="controls.companion_panel">
        <strong>Use Old Android Tablet, iPad, iPhone, or Second Screen</strong>
        <span class="muted-text">
          Launch <code>our-daemon --host 0.0.0.0 --no-browser</code> on the radio host, connect your tablet/phone on Wi-Fi or USB-C tethering, and open the companion URL below in Chrome or Safari ("Add to Home Screen" installs fullscreen PWA mode):
        </span>
        <div class="row-wrap">
          <code class="badge badge-neutral" data-testid="controls.origin_url">{lanUrls[0] ?? currentOrigin}</code>
          <button
            type="button"
            data-testid="controls.copy_primary"
            aria-label="Copy companion device URL"
            title={TOOLTIPS.copyPrimaryCompanion}
            on:click={() => copyUrl(lanUrls[0] ?? currentOrigin)}
          >
            Copy URL
          </button>
          {#each lanUrls.slice(1) as extraUrl (extraUrl)}
            <code class="badge badge-neutral">{extraUrl}</code>
          {/each}
        </div>
        {#if lanUrls.length === 0}
          <span class="muted-text">
            No LAN IP advertised on loopback bind; restart daemon with <code>--host 0.0.0.0</code> when using external phones/tablets.
          </span>
        {/if}
      </div>

      <div class="table-scroll">
        <table>
          <thead>
            <tr>
              <th>Input Device</th>
              <th>Navigation &amp; Select</th>
              <th>Tuning &amp; Audio</th>
              <th>Safety &amp; Overlay</th>
            </tr>
          </thead>
          <tbody>
            <tr>
              <td><strong>Touchscreen</strong></td>
              <td>Large touch targets, Mobile bottom nav, Bezel drag dial</td>
              <td>Tap/swipe Waterfall, VFO Keypad (`K`), Scroll sliders</td>
              <td>2-step Confirm buttons, Always-visible Safety Strip</td>
            </tr>
            <tr>
              <td><strong>Keyboard / Mini-KB / Air Mouse</strong></td>
              <td>D-Pad Arrows (`Up/Down/Left/Right`) move focus, `Enter` activates</td>
              <td>`[` / `]` fine step, `Shift+[` / `]` 10x step, `M` Audio, `K` Keypad</td>
              <td>`Ctrl+K` / `/` Quick Tune, `?` Hub, `Esc` Safe RX / Close</td>
            </tr>
            <tr>
              <td><strong>Gamepad / Steam Deck / RP2040 D-Pad</strong></td>
              <td>D-Pad moves focus, `A` activates, `B` back, `LB`/`RB` switch tabs</td>
              <td>Left Stick tunes VFO (`1x`), Right Stick coarse (`10x`), `X` Audio, `Y` Keypad</td>
              <td>`Start` Quick Tune, `Back` Cycle Skin, `B` triggers Safe RX unkey if TX live</td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
{/if}
