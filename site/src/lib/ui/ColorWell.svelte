<script lang="ts">
	type Props = {
		/** Any CSS color, including a project color. Defaults to the inherited text color. */
		color?: string;
		selected?: boolean;
		open?: boolean;
		pressed?: boolean;
	};

	let { color = 'currentColor', selected = false, open = false, pressed = false }: Props = $props();
</script>

<span class={['color-well', { accent: selected || open, pressed }]}>
	<span class="paint" style:background={color}></span>
</span>

<style>
	.color-well {
		position: relative;
		display: inline-block;
		flex: 0 0 var(--color-tile-size, 40px);
		width: var(--color-tile-size, 40px);
		height: var(--color-tile-size, 40px);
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

	.accent .paint {
		box-shadow: inset 0 0 0 2px var(--accent-line);
	}

	.pressed .paint {
		scale: 0.94;
	}
</style>
