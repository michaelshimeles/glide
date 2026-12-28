<script lang="ts">
	import { GRADIENT_IDS, GRADIENTS, gradientCss, type GradientId } from './gradient.js';

	/** The inspector's gradient presets, six to a row like the app. */
	let {
		selected,
		pressed = null,
		width = 34,
		height = 34,
		gap = 8
	}: { selected: GradientId; pressed?: GradientId | null; width?: number; height?: number; gap?: number } = $props();
</script>

<div class="swatches" style:grid-template-columns="repeat(6, {width}px)" style:gap="{gap}px">
	{#each GRADIENT_IDS as id (id)}
		<span
			class={['swatch', { on: id === selected, pressed: id === pressed }]}
			style:height="{height}px"
			style:background={gradientCss(id)}
			title={GRADIENTS[id].name}
			data-target="gradient:{id}"
		></span>
	{/each}
</div>

<style>
	.swatches {
		display: grid;
	}

	.swatch {
		position: relative;
		overflow: hidden;
		border-radius: 6px;
		box-shadow: 0 0 0 1px var(--control-edge);
		transition:
			box-shadow 0.15s,
			scale 0.12s;
	}

	.on {
		box-shadow: 0 0 0 2.5px var(--accent-line);
	}

	.pressed {
		scale: 0.94;
	}
</style>
