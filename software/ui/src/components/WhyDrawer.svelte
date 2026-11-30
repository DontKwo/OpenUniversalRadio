<script lang="ts">
  import { activeView, showWhyDrawer, whyDrawerTab } from '../lib/stores';
  import { GLOSSARY_ENTRIES, RADIO_TIER_ITEMS, VIEW_TITLES } from '../lib/strings';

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
  $: filteredTiers = RADIO_TIER_ITEMS.filter((tier) => {
    if (!normalizedQuery) {
      return true;
    }
    return (
      tier.name.toLowerCase().includes(normalizedQuery) ||
      tier.summary.toLowerCase().includes(normalizedQuery) ||
      tier.keyParts.toLowerCase().includes(normalizedQuery) ||
      tier.upgradeRole.toLowerCase().includes(normalizedQuery)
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
        <h2 id="why-title">Why? Guide &amp; Reference</h2>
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

      <div class="row-wrap" role="tablist" aria-label="Why Drawer Tabs">
        <button
          type="button"
          role="tab"
          aria-selected={$whyDrawerTab === 'glossary'}
          class={$whyDrawerTab === 'glossary' ? 'btn-active' : ''}
          data-testid="why.tab_glossary"
          aria-label="Open RF glossary and screen explanation"
          title="RF Glossary & Screen Context"
          on:click={() => whyDrawerTab.set('glossary')}
        >
          RF Glossary
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={$whyDrawerTab === 'tiers'}
          class={$whyDrawerTab === 'tiers' ? 'btn-active' : ''}
          data-testid="why.tab_tiers"
          aria-label="Open hardware tiers and zero-dead-end upgrade guide"
          title="Hardware Tiers & Upgrade Guide"
          on:click={() => whyDrawerTab.set('tiers')}
        >
          Hardware Tiers &amp; Upgrades
        </button>
      </div>

      {#if $whyDrawerTab === 'glossary'}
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
      {:else}
        <div class="card-elevated stack" data-testid="why.tiers_overview">
          <strong>Zero-Dead-End Hardware Guarantee</strong>
          <span>
            Every tier in Open Universal Radio uses standard 50-ohm SMA/N ports, Anderson Powerpole DC distribution,
            and universal DE-9 interlocks. Earlier purchases become secondary monitors or exciters in future upgrades.
          </span>
        </div>

        <div class="field-group">
          <label class="field-label" for="why-tier-search">Filter Hardware Tiers</label>
          <input
            id="why-tier-search"
            type="search"
            data-testid="why.tier_search"
            aria-label="Search hardware tiers"
            title="Search Hardware Tiers"
            placeholder="Search Nano, Field, Pocket, Pro..."
            bind:value={searchTerm}
          />
        </div>

        {#if filteredTiers.length === 0}
          <p class="muted-text" data-testid="why.tiers_empty">No tiers match "{searchTerm}".</p>
        {:else}
          <div class="stack" data-testid="why.tiers_list">
            {#each filteredTiers as tier (tier.id)}
              <article class="card-elevated stack" data-testid={`why.tier_${tier.id}`}>
                <div class="row-wrap" style="justify-content: space-between;">
                  <strong>{tier.name}</strong>
                  <div class="row-wrap" style="gap: 0.35rem;">
                    <span class="badge badge-rx">{tier.budget}</span>
                    <span class="badge badge-neutral">{tier.timeSkill}</span>
                    {#if tier.zeroSoldering}
                      <span class="badge badge-warn">Zero Soldering</span>
                    {/if}
                  </div>
                </div>
                <span>{tier.summary}</span>
                <span class="muted-text"><strong>Parts:</strong> {tier.keyParts}</span>
                <span class="muted-text"><strong>Upgrade Role:</strong> {tier.upgradeRole}</span>
              </article>
            {/each}
          </div>
        {/if}
      {/if}
    </div>
  </div>
{/if}
