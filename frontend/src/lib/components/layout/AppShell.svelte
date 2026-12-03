<script lang="ts">
  import type { Snippet } from 'svelte'
  import { Check, Download, Link, ShieldCheck, SlidersHorizontal, Terminal } from '@lucide/svelte'

  interface Props {
    step: 0 | 1 | 2 | 3
    title: string
    children: Snippet
    actions?: Snippet
  }

  let { step, title, children, actions }: Props = $props()

  const steps = [
    { label: 'Preflight', icon: ShieldCheck },
    { label: 'Options', icon: SlidersHorizontal },
    { label: 'URLs', icon: Link },
    { label: 'Download', icon: Terminal },
  ]
</script>

<div class="win-app">
  <header class="win-titlebar">
    <div class="win-brand">
      <span class="win-brand-mark"><Download size={12} strokeWidth={2.2} /></span>
      <h2 class="win-brand-name">匠 Video Downloader</h2>
      <span class="win-version">v0.2.0</span>
    </div>
    <h1 class="win-page-title">{title}</h1>

    <nav class="win-stepper" aria-label="Progress">
      {#each steps as item, i}
        {@const Icon = item.icon}
        <div
          class="win-step"
          class:is-current={i === step}
          class:is-done={i < step}
          aria-current={i === step ? 'step' : undefined}
          aria-label={item.label}
          title={item.label}
        >
          <span class="win-step-marker">
            {#if i < step}
              <Check size={10} strokeWidth={2.6} />
            {:else}
              <Icon size={10} strokeWidth={2.2} />
            {/if}
          </span>
          {#if i < steps.length - 1}<span class="win-step-line" aria-hidden="true"></span>{/if}
        </div>
      {/each}
    </nav>

    {#if actions}
      <div class="win-actions">{@render actions()}</div>
    {/if}
  </header>

  <main class="win-main win-scroll">
    {@render children()}
  </main>
</div>
