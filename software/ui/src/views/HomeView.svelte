<script lang="ts">
  import SvgIcon from '../components/SvgIcon.svelte';
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import {
    activeComplexity,
    activeView,
    daemonStatus,
    refreshAllDaemonData,
    showWhyDrawer,
    taskList,
    whyDrawerTab,
  } from '../lib/stores';
  import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
  import type { TaskRecipe, ViewId } from '../lib/types';

  interface HomeTile {
    id: ViewId;
    testId: string;
    title: string;
    summary: string;
    expertOnly?: boolean;
    icon:
      | 'radio'
      | 'spectrum'
      | 'lookup'
      | 'transmit'
      | 'library'
      | 'map'
      | 'engineering'
      | 'learn'
      | 'alerts'
      | 'settings';
  }

  const HOME_TILES: HomeTile[] = [
    {
      id: 'listen',
      testId: 'home.tile_listen',
      title: 'Listen',
      summary: 'One-tap goals, antenna checks, and audio monitor',
      icon: 'radio',
    },
    {
      id: 'explore',
      testId: 'home.tile_explore',
      title: 'Explore',
      summary: 'Live spectrum scope, waterfall, and 30s IQ rewind',
      icon: 'spectrum',
    },
    {
      id: 'lookup',
      testId: 'home.tile_lookup',
      title: 'Look Up',
      summary: 'Decoded ADS-B aircraft, AIS ships, NOAA passes, APRS',
      icon: 'lookup',
    },
    {
      id: 'transmit',
      testId: 'home.tile_transmit',
      title: 'Transmit',
      summary: 'Hard Floor guard, drive ladder, safety interlock, PTT',
      icon: 'transmit',
    },
    {
      id: 'library',
      testId: 'home.tile_library',
      title: 'Library',
      summary: 'SigMF IQ captures, metadata viewer, and exports',
      icon: 'library',
    },
    {
      id: 'maps',
      testId: 'home.tile_maps',
      title: 'Maps',
      summary: 'Offline range radar plotting aircraft, ships, and packets',
      icon: 'map',
    },
    {
      id: 'engineering',
      testId: 'home.tile_engineering',
      title: 'Engineering',
      summary: 'OET-65 exposure, link budget, DC drop, digital twin',
      expertOnly: true,
      icon: 'engineering',
    },
    {
      id: 'learn',
      testId: 'home.tile_learn',
      title: 'Learn',
      summary: 'Guided OUR-Sim labs and interactive RF knowledge quiz',
      icon: 'learn',
    },
    {
      id: 'alerts',
      testId: 'home.tile_alerts',
      title: 'Alerts',
      summary: 'Occupancy watch rules and threshold trigger history',
      icon: 'alerts',
    },
    {
      id: 'settings',
      testId: 'home.tile_settings',
      title: 'Settings',
      summary: 'Themes, policy mode, YAML editor, firmware, AI Workbench',
      icon: 'settings',
    },
  ];

  let activatingId = '';

  $: recommendedNow = $taskList.filter((task) => task.recommended_now || task.suitability === 'good').slice(0, 3);
  $: visibleTiles = HOME_TILES.filter((tile) => !tile.expertOnly || $activeComplexity !== 'beginner');

  async function quickLaunchTask(task: TaskRecipe): Promise<void> {
    if (activatingId) {
      return;
    }
    activatingId = task.id;
    try {
      await apiClient.activateTask(task.id);
      await refreshAllDaemonData();
      pushToast('info', `Activated ${task.title}`);
      activeView.set('listen');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      activatingId = '';
    }
  }
</script>

<section class="stack" aria-label="Open Universal Radio Home Dashboard">
  <div class="card row-wrap" style="justify-content: space-between;">
    <div class="stack" style="gap: 0.2rem;">
      <h1 style="margin: 0; font-size: 1.35rem;">Open Universal Radio</h1>
      <span class="muted-text">
        Active: <strong class="mono">{formatFrequencyHz($daemonStatus.center_hz)}</strong> ({$daemonStatus.mode}) |
        Antenna: <strong>{$daemonStatus.telemetry.active_antenna}</strong> |
        Policy: <strong>{$daemonStatus.policy_mode}</strong>
      </span>
    </div>
    <button
      type="button"
      class="btn-primary"
      data-testid="home.quick_explore"
      aria-label="Jump to live spectrum waterfall"
      title={TOOLTIPS.homeQuickExplore}
      on:click={() => activeView.set('explore')}
    >
      <SvgIcon name="spectrum" sizePx={16} />
      Open Spectrum
    </button>
  </div>

  <div class="card stack" data-testid="home.hear_now_card">
    <div class="row-wrap" style="justify-content: space-between;">
      <strong>What can I hear right now?</strong>
      <button
        type="button"
        data-testid="home.see_all_tasks"
        aria-label="Open full Listen task list"
        title={TOOLTIPS.homeSeeAllTasks}
        on:click={() => activeView.set('listen')}
      >
        All Listen Tasks
      </button>
    </div>

    {#if recommendedNow.length === 0}
      <p class="muted-text">
        Connect to our-daemon or launch a task in Listen to score active signals against your antenna.
      </p>
    {:else}
      <div class="grid-cards">
        {#each recommendedNow as task (task.id)}
          <div class="card-elevated stack">
            <div class="row-wrap" style="justify-content: space-between;">
              <strong>{task.title}</strong>
              <span class="badge badge-rx">{task.status_chip ?? 'Good antenna, strong signal'}</span>
            </div>
            <span class="mono muted-text">{formatFrequencyHz(task.center_hz)} | {task.mode}</span>
            <button
              type="button"
              class="btn-primary"
              disabled={activatingId === task.id}
              data-testid="home.launch_task"
              data-item={task.id}
              aria-label={`Tune and listen to ${task.title}`}
              title={`Activate ${task.title}`}
              on:click={() => quickLaunchTask(task)}
            >
              {activatingId === task.id ? 'Tuning...' : 'Listen Now'}
            </button>
          </div>
        {/each}
      </div>
    {/if}
  </div>

  <div class="card stack" data-testid="home.build_radio_card">
    <div class="row-wrap" style="justify-content: space-between;">
      <div class="stack" style="gap: 0.15rem;">
        <strong>Hardware Tiers &amp; Zero-Dead-End Guarantee</strong>
        <span class="muted-text">
          8 modular tiers from $0 virtual simulator to $65 pocket receiver or $678 portable touchscreen transceiver with zero soldering.
        </span>
      </div>
      <div class="row-wrap">
        <button
          type="button"
          class="btn-primary"
          data-testid="home.view_tiers_guide"
          aria-label="Compare all 8 radio tiers in reference drawer"
          title={TOOLTIPS.homeViewTiers}
          on:click={() => {
            whyDrawerTab.set('tiers');
            showWhyDrawer.set(true);
          }}
        >
          Compare All Tiers
        </button>
        <button
          type="button"
          data-testid="home.learn_quick_build"
          aria-label="Open guided RF labs and assembly tutorials"
          title={TOOLTIPS.homeLearnBuild}
          on:click={() => activeView.set('learn')}
        >
          Guided Labs
        </button>
      </div>
    </div>
  </div>

  <div class="grid-cards" data-testid="home.tiles_grid">
    {#each visibleTiles as tile (tile.id)}
      <button
        type="button"
        class="card stack"
        style="align-items: flex-start; text-align: left; justify-content: space-between;"
        data-testid="home.tile_btn"
        data-item={tile.id}
        aria-label={`Open ${tile.title} workspace`}
        title={tile.summary}
        on:click={() => activeView.set(tile.id)}
      >
        <div class="row-wrap">
          <SvgIcon name={tile.icon} sizePx={20} />
          <strong style="font-size: 1.05rem;">{tile.title}</strong>
        </div>
        <span class="muted-text">{tile.summary}</span>
      </button>
    {/each}
  </div>
</section>
