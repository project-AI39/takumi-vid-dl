<script lang="ts">
  import { onMount } from 'svelte'
  import Bootstrap from './Bootstrap.svelte'
  import Options from './Options.svelte'
  import Run from './Run.svelte'
  import Execution from './Execution.svelte'

  let screen = $state<'bootstrap' | 'options' | 'run' | 'execution'>('bootstrap')
  let optionsCommand = $state('')
  let runArgv = $state<string[]>([])
  let runUrls = $state('')
  let runOutputFolder = $state('')
  let bootstrapDone = $state(false)

  /** Smoothly interpolate the UI scale with the window's shorter side. */
  onMount(() => {
    const points: [number, number][] = [
      [480, 1.7],
      [720, 1.8],
      [1080, 2.2],
      [1440, 2.8],
      [2160, 4.5],
    ]
    const update = () => {
      const vmin = Math.min(window.innerWidth, window.innerHeight)
      let scale = points[0][1]
      if (vmin <= points[0][0]) {
        scale = points[0][1]
      } else {
        for (let i = 0; i < points.length - 1; i++) {
          const [x0, y0] = points[i]
          const [x1, y1] = points[i + 1]
          if (vmin <= x1) {
            scale = y0 + ((y1 - y0) * (vmin - x0)) / (x1 - x0)
            break
          }
          scale = y1
        }
      }
      document.documentElement.style.setProperty('--ui-scale', scale.toFixed(3))
    }
    update()
    window.addEventListener('resize', update)
    return () => window.removeEventListener('resize', update)
  })
</script>

{#if screen === 'bootstrap'}
  <Bootstrap bootstrapDone={bootstrapDone} onnext={() => { bootstrapDone = true; screen = 'options' }} />
{:else if screen === 'options'}
  <Options onnext={(cmd: string) => { optionsCommand = cmd; screen = 'run' }} />
{:else if screen === 'run'}
  <Run optionsCommand={optionsCommand} onBack={() => (screen = 'options')} onrun={(argv: string[]) => { runArgv = argv; screen = 'execution' }} bind:urls={runUrls} bind:outputFolder={runOutputFolder} />
{:else}
  <Execution argv={runArgv} onBack={() => (screen = 'options')} />
{/if}
