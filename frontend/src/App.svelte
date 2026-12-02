<script lang="ts">
  import Options from './Options.svelte'
  import Run from './Run.svelte'

  let screen = $state<'options' | 'run'>('options')
  let optionsCommand = $state('')
</script>

{#if screen === 'options'}
  <Options onnext={(cmd: string) => { optionsCommand = cmd; screen = 'run' }} />
{:else}
  <Run optionsCommand={optionsCommand} onBack={() => (screen = 'options')} />
{/if}