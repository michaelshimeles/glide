<script lang="ts">
	/** An inspector row: label, value field and slider. `value` runs from 0 to 1. */
	let { label, value, text, active = false }: { label: string; value: number; text: string; active?: boolean } =
		$props();
</script>

<div class="row">
	<span class="label">{label}</span>
	<span class="field">{text}</span>
	<span class="slider">
		<span class="rail"></span>
		<span class="fill" style:width="{value * 100}%"></span>
		<span class={['knob', { active }]} style:left="calc(7px + {value} * (100% - 30px))"></span>
	</span>
</div>

<style>
	.row {
		display: flex;
		align-items: center;
		gap: var(--gap-sibling, 8px);
		height: var(--control-height, 30px);
	}

	.label {
		flex: 1;
		color: var(--text);
		font-size: var(--body-size, 13px);
	}

	.field {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 50px;
		min-height: var(--control-height, 30px);
		padding: 2px 0;
		border-radius: 5px;
		background: var(--field);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
		color: var(--text);
		font-size: var(--body-size, 13px);
		line-height: 16px;
		text-align: center;
		font-variant-numeric: tabular-nums;
	}

	.slider {
		position: relative;
		width: 96px;
		height: 16px;
	}

	.rail,
	.fill {
		position: absolute;
		left: 0;
		top: 6px;
		height: 4px;
		border-radius: 2px;
	}

	.rail {
		right: 0;
		background: var(--separator);
	}

	.fill {
		background: var(--accent-line);
	}

	.knob {
		position: absolute;
		top: 2px;
		width: 16px;
		height: 12px;
		border-radius: 6px;
		background: var(--knob);
		box-shadow: 0 1px 3px rgba(0, 0, 0, 0.28);
	}

	.knob.active {
		box-shadow: 0 2px 5px rgba(0, 0, 0, 0.35);
	}
</style>
