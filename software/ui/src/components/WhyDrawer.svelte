<script lang="ts">
  import { activeView, showWhyDrawer } from '../lib/stores';
  import { GLOSSARY_ENTRIES, VIEW_TITLES } from '../lib/strings';

  let searchTerm = '';

  $: currentMeta = VIEW_TITLES[$activeView];
  $: normalizedQuery = searchTerm.trim().toLowerCase();
  $: filteredEntries = GLOSSARY_ENTRIES.filter((entry) => {
    if (!normalizedQuery) {
      return true;
    }
    return (
      entry.term.toLowerCase().includes(normalizedQuery) ||
      entry.summary.toLowerCase().includes(normalizedQuery) ||
      entry.safetyNote.toLowerCase().includes(normalizedQuery)
    );
  });

  function closeDrawer(): void {
    showWhyDrawer.set(false);
  }

  function handleWindowKey(event: KeyboardEvent): void {
    if (event.key === 'Escape' && $showWhyDrawer) {
      closeDrawer();
    }
  }
</script>

<svelte:window on:keydown={handleWindowKey} />

{#if $showWhyDrawer}
  <div
    class="drawer-backdrop"
    role="presentation"
    on:click|self={closeDrawer}
  >
    <div
      class="drawer-panel stack"
      role="dialog"
      aria-modal="true"
      aria-labelledby="why-title"
      data-testid="why.drawer"
    >
      <div class="row-wrap" style="justify-content: space-between;">
        <h2 id="why-title">Why? Guide &amp; RF Glossary</h2>
        <button
          type="button"
          data-testid="why.close"
          aria-label="Close Why glossary drawer"
          title="Close Why Drawer"
          on:click={closeDrawer}
        >
          Close
        </button>
      </div>

      <div class="card-elevated stack" data-testid="why.context">
        <strong>About {currentMeta.label} Screen</strong>
        <span>{currentMeta.why}</span>
      </div>

      <div class="field-group">
        <label class="field-label" for="why-search">Filter RF Glossary</label>
        <input
          id="why-search"
          type="search"
          data-testid="why.search"
          aria-label="Search RF glossary terms"
          title="Search RF Glossary"
          placeholder="Search Hard Floor, LPF, OET-65..."
          bind:value={searchTerm}
        />
      </div>

      {#if filteredEntries.length === 0}
        <p class="muted-text" data-testid="why.empty">No glossary entries match "{searchTerm}".</p>
      {:else}
        <div class="stack" data-testid="why.entries">
          {#each filteredEntries as item (item.id)}
            <article class="card-elevated stack">
              <strong>{item.term}</strong>
              <span>{item.summary}</span>
              <span class="muted-text">Safety Note: {item.safetyNote}</span>
            </article>
          {/each}
        </div>
      {/if}
    </div>
  </div>
{/if}
