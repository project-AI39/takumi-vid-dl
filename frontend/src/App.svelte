<script lang="ts">
  import Bootstrap from './Bootstrap.svelte'
  import Options from './Options.svelte'
  import Run from './Run.svelte'
  import Execution from './Execution.svelte'
  import { onMount } from 'svelte'

  let screen = $state<'bootstrap' | 'options' | 'run' | 'execution'>('bootstrap')
  let optionsCommand = $state('')
  let runArgv = $state<string[]>([])
  let runUrls = $state('')
  let runOutputFolder = $state('')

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
  <Options onnext={(cmd: string) => { optionsCommand = cmd; screen = 'run' }} onback={() => (screen = 'bootstrap')} />
{:else if screen === 'run'}
  <Run optionsCommand={optionsCommand} onBack={() => (screen = 'options')} onrun={(argv: string[]) => { runArgv = argv; screen = 'execution' }} bind:urls={runUrls} bind:outputFolder={runOutputFolder} />
{:else}
  <Execution argv={runArgv} />
{/if}