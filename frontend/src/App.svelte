<script lang="ts">
  import Bootstrap from './Bootstrap.svelte'
  import Options from './Options.svelte'
  import Run from './Run.svelte'
  import { onMount } from 'svelte'

  let screen = $state<'bootstrap' | 'options' | 'run'>('bootstrap')
  let optionsCommand = $state('')

  onMount(() => {
    const handler = () => {
      screen = 'options'
    }
    window.addEventListener('bootstrap-done', handler)
    return () => window.removeEventListener('bootstrap-done', handler)
  })
</script>

{#if screen === 'bootstrap'}
  <Bootstrap />
{:else if screen === 'options'}
  <Options onnext={(cmd: string) => { optionsCommand = cmd; screen = 'run' }} />
{:else}
  <Run optionsCommand={optionsCommand} onBack={() => (screen = 'options')} />
{/if}