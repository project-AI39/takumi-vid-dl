<script lang="ts">
  import { Button } from '$lib/components/ui/button'
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'

  interface Props {
    optionsCommand: string
    onBack: () => void
    onrun?: (argv: string[]) => void
    urls?: string
    outputFolder?: string
  }

  let { optionsCommand, onBack, onrun, urls = $bindable(''), outputFolder = $bindable('') }: Props = $props()

  function buildArgv(): string[] {
    const optionsTokens = optionsCommand.split(/\s+/).filter(Boolean)
    const urlLines = urls
      .split(/\n/)
      .map((line) => line.trim())
      .filter(Boolean)
    return [
      ...optionsTokens,
      ...(outputFolder ? ['--output-dir', outputFolder] : []),
      ...urlLines,
    ]
  }

  async function selectFolder() {
    try {
      const folder = await invoke<string | null>('select_folder')
      if (folder) {
        outputFolder = folder
      }
    } catch (e) {
      console.error('select_folder failed', e)
    }
  }

  const commandPreview = $derived(
    [optionsCommand, outputFolder ? `--output-dir "${outputFolder}"` : '', urls]
      .filter(Boolean)
      .join(' ')
  )
</script>

<main class="h-screen flex flex-col bg-background text-foreground overflow-hidden">
  <header class="flex items-center justify-between px-4 py-2 border-b shrink-0">
    <div class="flex items-center gap-2">
      <h1 class="text-sm font-semibold">実行設定</h1>
    </div>
    <Button variant="ghost" size="sm" onclick={onBack}>← 戻る</Button>
  </header>

  <div class="flex-1 min-h-0 flex flex-col gap-3 p-3">
    <!-- 出力フォルダ -->
    <div class="flex flex-col gap-1.5 shrink-0">
      <label class="text-xs font-medium" for="output-folder">出力フォルダ</label>
      <div class="flex gap-2">
        <input
          id="output-folder"
          class="flex-1 border border-border rounded px-3 py-1.5 text-xs font-mono bg-card text-foreground"
          bind:value={outputFolder}
          placeholder="C:\output"
        />
        <Button variant="outline" size="sm" onclick={selectFolder}>📁</Button>
      </div>
    </div>

    <!-- URL 入力 -->
    <div class="flex flex-col gap-1.5 flex-1 min-h-0">
      <label class="text-xs font-medium" for="urls">URLs (1行1URL)</label>
      <textarea
        id="urls"
        class="flex-1 w-full min-h-0 bg-card border border-border rounded-md p-2 font-mono text-xs text-foreground resize-none outline-none focus:ring-1 focus:ring-primary"
        bind:value={urls}
        placeholder="https://www.youtube.com/watch?v=..."
      ></textarea>
    </div>

    <!-- コマンドプレビュー -->
    <div class="flex flex-col gap-1.5 shrink-0">
      <span class="text-xs font-medium">実行コマンド</span>
      <pre class="bg-muted rounded p-2 text-xs font-mono whitespace-pre-wrap break-all min-h-[2rem] max-h-[4rem] overflow-y-auto">{commandPreview || '(コマンドがここに表示されます)'}</pre>
    </div>

    <!-- 実行ボタン -->
    <div class="flex justify-end shrink-0">
      <Button onclick={() => { if (onrun) onrun(buildArgv()) }}>▶ 実行</Button>
    </div>
  </div>
</main>
" path">
D:\mycode\takumi-vid-dl\frontend\src\Run.svelte