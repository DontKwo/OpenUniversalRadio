<script lang="ts">
  import { activeView } from '../lib/stores';
  import AlertsView from '../views/AlertsView.svelte';
  import EngineeringView from '../views/EngineeringView.svelte';
  import ExploreView from '../views/ExploreView.svelte';
  import HomeView from '../views/HomeView.svelte';
  import LearnView from '../views/LearnView.svelte';
  import LibraryView from '../views/LibraryView.svelte';
  import ListenView from '../views/ListenView.svelte';
  import LookUpView from '../views/LookUpView.svelte';
  import MapsView from '../views/MapsView.svelte';
  import SettingsView from '../views/SettingsView.svelte';
  import TransmitView from '../views/TransmitView.svelte';
</script>

{#if $activeView === 'home'}
  <HomeView />
{:else if $activeView === 'listen'}
  <ListenView />
{:else if $activeView === 'explore'}
  <ExploreView />
{:else if $activeView === 'lookup'}
  <LookUpView />
{:else if $activeView === 'transmit'}
  <TransmitView />
{:else if $activeView === 'library'}
  <LibraryView />
{:else if $activeView === 'maps'}
  <MapsView />
{:else if $activeView === 'engineering'}
  <EngineeringView />
{:else if $activeView === 'learn'}
  <LearnView />
{:else if $activeView === 'alerts'}
  <AlertsView />
{:else}
  <SettingsView />
{/if}
