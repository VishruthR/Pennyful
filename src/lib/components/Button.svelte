<!-- @component
  A reusable button component.
  Supports full-width mode, form submission types, and custom colors.
-->

<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  interface Props extends HTMLButtonAttributes {
    fullWidth?: boolean;
    color?: string;
    children: Snippet;
    loading?: boolean;
    loadingText?: string;
  }

  let {
    fullWidth = false,
    color,
    children,
    type = "button",
    loading,
    loadingText,
    ...restProps
  }: Props = $props();

  const showLoading = $derived(loading && loadingText);
</script>

<button
  class="btn paragraph-bold"
  class:full-width={fullWidth}
  class:custom-color={color}
  style:--btn-color={color}
  disabled={restProps.disabled || loading}
  {type}
  {...restProps}
>
  <div class="grid-placement" class:hidden={!showLoading}>
    <Icon icon="line-md:loading-loop" />
    {loadingText}
  </div>

  <div class="grid-placement" class:hidden={showLoading}>
    {@render children()}
  </div>
</button>

<style>
  .btn {
    display: inline-grid;
    /* display: inline-flex; */
    /* align-items: center; */
    /* justify-content: center; */
    place-items: center;
    gap: 8px;
    padding: 16px 32px;
    border-radius: 10px;
    border: 2px solid var(--grey-300);
    background-color: var(--pure-white);
    color: var(--grey-500);
    cursor: pointer;
    transition:
      background-color 0.15s ease,
      color 0.15s ease,
      border-color 0.15s ease;
  }

  .btn.custom-color {
    border-color: var(--btn-color);
    color: var(--btn-color);
  }

  .btn:hover:not(:disabled) {
    background-color: var(--grey-300);
    border-color: var(--grey-300);
    color: var(--pure-white);
  }

  .btn:active:not(:disabled) {
    background-color: var(--grey-500);
    border-color: var(--grey-500);
    color: var(--pure-white);
  }

  .btn.custom-color:hover:not(:disabled),
  .btn.custom-color:active:not(:disabled) {
    background-color: var(--btn-color);
    border-color: var(--btn-color);
    color: var(--pure-white);
  }

  .btn:focus-visible {
    outline: 2px solid var(--grey-500);
    outline-offset: 2px;
  }

  .btn.custom-color:focus-visible {
    outline-color: var(--btn-color);
  }

  .btn:disabled {
    background-color: var(--grey-50);
    border-color: var(--grey-100);
    color: var(--grey-200);
    cursor: not-allowed;
  }

  .grid-placement {
    grid-area: 1 / 1;
  }

  .hidden {
    visibility: hidden;
  }

  .full-width {
    width: 100%;
  }
</style>
