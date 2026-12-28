<script lang="ts">
	import { GRADIENT_IDS, GRADIENTS, type GradientId } from './gradient.js';

	type Props = {
		selected: GradientId;
		pressed?: GradientId | null;
		/** Fixed square side in pixels. Omit to fill the parent's content width. */
		tileSize?: number;
		/** Space between tiles in pixels; there is no trailing gap. */
		gap?: number;
		/** @deprecated Use `tileSize`. Retained for existing fixed-size callers. */
		width?: number;
		/** @deprecated Use `tileSize`. Retained for existing fixed-size callers. */
		height?: number;
	};

	let { selected, pressed = null, tileSize, gap = 8, width, height }: Props = $props();
	let fixed = $derived(tileSize !== undefined || width !== undefined || height !== undefined);
	let tileWidth = $derived(tileSize ?? width ?? height ?? 40);
	let tileHeight = $derived(tileSize ?? height ?? width ?? 40);

	// The native picker paints a diagonal mesh for every preset. Canvas angles
	// remain in gradient.ts and are intentionally not used for these thumbnails.
	const tileGradientCss = (id: GradientId) => {
		const gradient = GRADIENTS[id];
		return `linear-gradient(135deg, ${gradient.from}, ${gradient.to})`;
	};
</script>

<div class={['swatches', { fixed }]} style:column-gap="{gap}px">
	{#each GRADIENT_IDS as id (id)}
		<span
			class={['swatch', { on: id === selected, pressed: id === pressed }]}
			style:width={fixed ? `${tileWidth}px` : null}
			style:height={fixed ? `${tileHeight}px` : null}
			title={GRADIENTS[id].name}
			data-target="gradient:{id}"
		>
			<span class="paint" style:background={tileGradientCss(id)}></span>
		</span>
	{/each}
</div>

<style>
	.swatches {
		display: flex;
		flex-wrap: nowrap;
		align-items: flex-start;
		width: 100%;
		min-width: 0;
	}

	.swatch {
		position: relative;
		flex: 1 1 0;
		min-width: 0;
		aspect-ratio: 1;
	}

	.fixed {
		flex: none;
		width: max-content;
	}

	.fixed .swatch {
		flex: none;
		aspect-ratio: auto;
	}

	.paint {
		position: absolute;
		inset: 1px;
		display: block;
		border-radius: 6px;
		box-shadow: inset 0 0 0 1px var(--control-edge);
		transition:
			box-shadow 0.15s,
			scale 0.12s;
	}

	.on .paint {
		box-shadow: inset 0 0 0 2px var(--accent-line);
	}

	.pressed .paint {
		scale: 0.94;
	}
</style>
