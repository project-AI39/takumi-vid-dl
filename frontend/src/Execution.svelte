<script lang="ts">
  import { Button } from '$lib/components/ui/button'
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'

  interface Props {
    argv: string[]
    onBack: () => void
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
          // run_ytdlp を実行
          await invoke('run_ytdlp', { argv })
          showBackToTop = true
        } catch (err) {
          console.error('run_ytdlp failed', err)
          showBackToTop = true
        }
      })()
    } else {
      // ブラウザ用モックログ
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
    }

    return () => {
      if (unlisten) unlisten()
    }
  })

  function handleScroll() {
    if (!viewport) return
    const { scrollTop, scrollHeight, clientHeight } = viewport
    // ユーザーが手動でスクロールしたら autoScroll を off
    if (scrollTop + clientHeight < scrollHeight - 10) {
      autoScroll = false
    } else {
      autoScroll = true
    }
  }

  function scrollToTop() {
    if (viewport) viewport.scrollTop = 0
  }

  function scrollToBottom() {
    if (viewport) viewport.scrollTop = viewport.scrollHeight
    autoScroll = true
  }
</script>

<main class="min-h-screen flex flex-col gap-3 sm:gap-4 p-3 sm:p-4 md:p-6 bg-slate-100 dark:bg-slate-900 text-slate-800 dark:text-slate-100">
  <div class="flex justify-between items-center">
    <h1 class="text-xl sm:text-2xl font-bold">Execution Log</h1>
    <label class="flex items-center gap-2 text-xs sm:text-sm">
      <input type="checkbox" bind:checked={autoScroll} class="rounded" />
      常に最新行を表示
    </label>
  </div>

  <div
    class="flex-1 min-h-0 overflow-y-auto bg-slate-900 text-slate-100 rounded-lg p-3 font-mono text-xs sm:text-sm"
    bind:this={viewport}
    onscroll={handleScroll}
  >
    {#each logs as log}
      <div class={log.stderr ? 'text-red-400' : 'text-slate-100'}>{log.text}</div>
    {/each}
    {#if logs.length === 0}
      <div class="text-slate-500">ログ待機中...</div>
    {/if}
  </div>

  <div class="flex justify-between items-center">
    <button
      class="w-10 h-8 sm:w-12 sm:h-9 rounded bg-slate-400 text-white font-bold flex items-center justify-center hover:bg-slate-500 text-sm sm:text-base"
      onclick={onBack}
    >←</button>
    {#if showBackToTop}
      <button
        class="px-3 py-1.5 sm:px-4 sm:py-2 rounded bg-blue-600 text-white text-xs sm:text-sm font-bold hover:bg-blue-700"
        onclick={scrollToTop}
      >↑ 最初に戻る</button>
    {/if}
    {#if !autoScroll}
      <button
        class="px-3 py-1.5 sm:px-4 sm:py-2 rounded bg-green-600 text-white text-xs sm:text-sm font-bold hover:bg-green-700"
        onclick={scrollToBottom}
      >↓ 最新へ</button>
    {/if}
  </div>
</main>