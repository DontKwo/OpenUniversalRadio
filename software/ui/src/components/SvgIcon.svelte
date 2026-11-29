<script lang="ts">
  export let name:
    | 'radio'
    | 'spectrum'
    | 'lookup'
    | 'transmit'
    | 'library'
    | 'map'
    | 'engineering'
    | 'learn'
    | 'alerts'
    | 'settings'
    | 'home'
    | 'shield'
    | 'help'
    | 'wrench'
    | 'test';
  export let sizePx = 18;
</script>

<svg
  width={sizePx}
  height={sizePx}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="2"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#if name === 'home'}
    <path d="M3 10.5L12 3l9 7.5" />
    <path d="M5 9.5V21h14V9.5" />
  {:else if name === 'radio'}
    <rect x="3" y="7" width="18" height="13" rx="2" />
    <path d="M7 7L16 3" />
    <circle cx="9" cy="14" r="2.5" />
    <path d="M15 12h3M15 15h3" />
  {:else if name === 'spectrum'}
    <path d="M3 18h18" />
    <path d="M4 15l3-4 3 2 3-8 3 6 4-3" />
  {:else if name === 'lookup'}
    <circle cx="11" cy="11" r="7" />
    <path d="M21 21l-4.35-4.35" />
  {:else if name === 'transmit'}
    <path d="M12 12v8" />
    <path d="M8 20h8" />
    <circle cx="12" cy="10" r="2" />
    <path d="M7.5 6.5a6.5 6.5 0 0 1 9 0" />
    <path d="M4.5 3.5a11 11 0 0 1 15 0" />
  {:else if name === 'library'}
    <rect x="4" y="4" width="4" height="16" />
    <rect x="10" y="4" width="4" height="16" />
    <path d="M16 5l4 15" />
  {:else if name === 'map'}
    <circle cx="12" cy="12" r="9" />
    <circle cx="12" cy="12" r="4" />
    <path d="M12 3v18M3 12h18" />
  {:else if name === 'engineering'}
    <path d="M14.7 6.3a4 4 0 0 0-5.4 5.4L4 17l3 3 5.3-5.3a4 4 0 0 0 5.4-5.4l-2.5 2.5-2-2 2.5-2.5z" />
  {:else if name === 'learn'}
    <path d="M2 7l10-4 10 4-10 4-10-4z" />
    <path d="M6 9.5v5.5c0 1.7 2.7 3 6 3s6-1.3 6-3V9.5" />
  {:else if name === 'alerts'}
    <path d="M18 8a6 6 0 0 0-12 0c0 7-3 9-3 9h18s-3-2-3-9" />
    <path d="M13.73 21a2 2 0 0 1-3.46 0" />
  {:else if name === 'settings'}
    <circle cx="12" cy="12" r="3" />
    <path d="M12 2v3M12 19v3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M2 12h3M19 12h3M4.9 19.1L7 17M17 7l2.1-2.1" />
  {:else if name === 'shield'}
    <path d="M12 2l8 4v6c0 5-3.4 9.3-8 10-4.6-.7-8-5-8-10V6l8-4z" />
  {:else if name === 'help'}
    <circle cx="12" cy="12" r="9" />
    <path d="M9.5 9a2.5 2.5 0 0 1 4.8.8c0 1.7-2.3 2.2-2.3 3.7" />
    <circle cx="12" cy="17" r="0.6" />
  {:else if name === 'wrench'}
    <path d="M4 20h16" />
    <path d="M7 16l5-10 5 10" />
    <path d="M9 12h6" />
  {:else}
    <path d="M9 12l2 2 4-4" />
    <circle cx="12" cy="12" r="9" />
  {/if}
</svg>
