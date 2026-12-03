<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'
  import AppShell from '$lib/components/layout/AppShell.svelte'
  import { ArrowDown, ArrowLeft, Check, LoaderCircle } from '@lucide/svelte'

  interface Props {
    argv: string[]
    onBack?: () => void
  }

  let { argv, onBack }: Props = $props()

  interface LogLine {
    text: string
    stderr: boolean
  }

  let logs = $state<LogLine[]>([])
  let autoScroll = $state(true)
  let showBackToTop = $state(false)
  let viewport: HTMLElement | undefined = $state()

  onMount(() => {
    const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
    let unlisten: (() => void) | null = null

    if (isTauri) {
      ;(async () => {
        try {
          unlisten = await listen<LogLine>('log', (e) => {
            logs = [...logs, e.payload]
            if (autoScroll && viewport) {
              requestAnimationFrame(() => {
                if (viewport) viewport.scrollTop = viewport.scrollHeight
              })
            }
          })
          await invoke('run_ytdlp', { argv })
          showBackToTop = true
        } catch (err) {
          console.error('run_ytdlp failed', err)
          showBackToTop = true
        }
      })()
    } else {
      const mockLines = [
        '2026.12.02.154008',
        '[youtube] VIDEO_ID: Downloading webpage',
        '[download] Destination: video.webm',
        '[download] 100% of 10.00MiB',
        'Download complete.',
      ]
      let i = 0
      const interval = setInterval(() => {
        if (i < mockLines.length) {
          logs = [...logs, { text: mockLines[i], stderr: false }]
          if (autoScroll && viewport) {
            requestAnimationFrame(() => {
              if (viewport) viewport.scrollTop = viewport.scrollHeight
            })
          }
          i++
        } else {
          clearInterval(interval)
          showBackToTop = true
        }
      }, 500)
      return () => clearInterval(interval)
    }

    return () => {
      if (unlisten) unlisten()
    }
  })

  function handleScroll() {
    if (!viewport) return
    const { scrollTop, scrollHeight, clientHeight } = viewport
    autoScroll = scrollTop + clientHeight >= scrollHeight - 10
  }

  function scrollToBottom() {
    if (viewport) viewport.scrollTop = viewport.scrollHeight
    autoScroll = true
  }
</script>

<AppShell step={3} title="DOWNLOAD">
  <div class="terminal-frame">
    <div class="terminal-bar">
      <span class="terminal-dots" aria-hidden="true">
        <span class="terminal-dot"></span>
        <span class="terminal-dot"></span>
        <span class="terminal-dot"></span>
      </span>
      <span class="terminal-status" aria-label={showBackToTop ? 'done' : 'running'}>
        {#if showBackToTop}
          <Check size={11} />
        {:else}
          <LoaderCircle size={11} class="spin" />
        {/if}
      </span>
    </div>
    <div class="terminal win-scroll" bind:this={viewport} onscroll={handleScroll}>
      {#each logs as log, i}
        <div class="terminal-line" class:is-stderr={log.stderr}>
          <span class="terminal-line-no">{String(i + 1).padStart(3, ' ')}</span>
          <span class="terminal-line-text">{log.text}</span>
        </div>
      {:else}
        <div class="terminal-empty">...</div>
      {/each}
    </div>
  </div>

  {#snippet actions()}
    <label class="switch" title="Auto scroll" aria-label="Auto scroll">
      <input
        type="checkbox"
        checked={autoScroll}
        onchange={(e) => {
          autoScroll = e.currentTarget.checked
          if (autoScroll) scrollToBottom()
        }}
      />
      <span class="switch-track" aria-hidden="true"></span>
      <ArrowDown size={11} aria-hidden="true" />
    </label>
    <button class="btn btn--primary btn--icon" disabled={!showBackToTop} onclick={onBack} title="Back" aria-label="Back">
      <ArrowLeft size={12} />
    </button>
  {/snippet}
</AppShell>

<style>
  .terminal-frame {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
    border: 1px solid #3b3b3b;
    border-radius: 4px;
    overflow: hidden;
  }
  .terminal-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex: 0 0 auto;
    padding: calc(4px * var(--ui-scale)) calc(8px * var(--ui-scale));
    background: #2d2d2d;
    border-bottom: 1px solid #3b3b3b;
  }
  .terminal-dots {
    display: flex;
    gap: calc(4px * var(--ui-scale));
  }
  .terminal-dot {
    width: calc(8px * var(--ui-scale));
    height: calc(8px * var(--ui-scale));
    border-radius: 50%;
    background: #5a5a5a;
  }
  .terminal-status {
    display: grid;
    place-items: center;
    color: #d6d6d6;
  }
  .terminal-frame .terminal {
    flex: 1 1 auto;
    height: auto;
  }
</style>
