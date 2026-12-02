<script lang="ts">
  import { Button } from '$lib/components/ui/button'
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'

  let greeting = $state('')
  let name = $state('')
  let progress = $state<any[]>([])
  let bootstrapDone = $state(false)

  async function greet() {
    greeting = await invoke<string>('greet', { name })
  }

  async function runBootstrap() {
    progress = []
    bootstrapDone = false
    const unlisten = await listen('progress', (e) => {
      progress = [...progress, e.payload]
    })
    const doneUnlisten = await listen('bootstrap-done', () => {
      bootstrapDone = true
    })
    try {
      await invoke('bootstrap')
      bootstrapDone = true
    } catch (e) {
      progress = [...progress, { Failed: { message: String(e) } }]
    } finally {
      unlisten()
      doneUnlisten()
    }
  }
</script>

<main class="min-h-screen flex flex-col items-center justify-center gap-4 p-8">
  <h1 class="text-3xl font-bold">Takumi Vid DL</h1>
  <p class="text-muted-foreground">Tauri 2 + Svelte 5 + shadcn-svelte foundation</p>
  <div class="flex gap-2">
    <input
      class="border rounded px-3 py-2"
      bind:value={name}
      placeholder="Enter your name"
    />
    <Button onclick={greet}>Greet</Button>
  </div>
  {#if greeting}
    <p class="text-lg">{greeting}</p>
  {/if}
  <Button onclick={runBootstrap} variant="outline">Run Bootstrap</Button>
  {#if bootstrapDone}
    <p class="text-green-600">Bootstrap done</p>
  {/if}
  <ul class="text-xs text-left max-h-60 overflow-auto w-full">
    {#each progress as p}
      <li>{JSON.stringify(p)}</li>
    {/each}
  </ul>
</main>