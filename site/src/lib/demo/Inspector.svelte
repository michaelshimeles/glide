<script lang="ts" module>
	export type Tab = 'background' | 'cursor';
	export type Smoothing = 'Smooth' | 'Off';
</script>

<script lang="ts">
	import Segmented from '#lib/ui/Segmented.svelte';
	import Icon from '#lib/ui/Icon.svelte';
	import Rail from './Rail.svelte';
	import Slider from '#lib/ui/Slider.svelte';
	import GradientSwatches from '#lib/ui/GradientSwatches.svelte';
	import { GRADIENTS, type GradientId } from '#lib/ui/gradient.js';

	type Props = {
		tab: Tab;
		smoothing: Smoothing;
		gradient: GradientId;
		padding: number;
		roundness: number;
		/** The control under the pointer's button, if any. */
		pressed?: string | null;
	};

	/** The editor's inspector (`inspector.rs`) with the Canvas and Cursor tabs. */
	let { tab, smoothing, gradient, padding, roundness, pressed = null }: Props = $props();

	const SMOOTHING = ['Smooth', 'Medium', 'Rapid', 'Off'];
</script>

{#snippet toggle(label: string, on: boolean)}
	<div class="row">
		<span>{label}</span>
		<span class={['switch', { on }]}><span></span></span>
	</div>
{/snippet}

<Rail {tab} {pressed} />
<div class="inspector">

	{#if tab === 'background'}
		<section>
			<h5>Background</h5>
			<Segmented items={['Gradient', 'Color', 'Image']} selected={0} stretch />
			<GradientSwatches selected={gradient} pressed={pressed?.startsWith('gradient:') ? (pressed.slice(9) as GradientId) : null} />
			<Slider label="Angle" value={GRADIENTS[gradient].angle / 360} text="{GRADIENTS[gradient].angle}°" />
			<div class="row">
				<span>From</span>
				<span class="color" style:background={GRADIENTS[gradient].from}></span>
			</div>
			<div class="row">
				<span>To</span>
				<span class="color" style:background={GRADIENTS[gradient].to}></span>
			</div>
		</section>
		<section>
			<h5>Frame</h5>
			<div class="row">
				<span>Aspect ratio</span>
				<span class="combo">Auto <Icon name="angle-down" size={12} class="chevron" /></span>
			</div>
			<div class="row">
				<span>Device</span>
				<span class="combo">None <Icon name="angle-down" size={12} class="chevron" /></span>
			</div>
			<div data-target="padding">
				<Slider label="Padding" value={padding / 40} text="{Number(padding.toFixed(1))}%" active={pressed === 'padding'} />
			</div>
			<div data-target="roundness">
				<Slider
					label="Roundness"
					value={roundness / 60}
					text="{Math.round(roundness)} px"
					active={pressed === 'roundness'}
				/>
			</div>
			<Slider label="Inset" value={0} text="0 px" />
		</section>
		<section>
			<h5>Shadow</h5>
			<Slider label="Intensity" value={0.75} text="75%" />
			<Slider label="Angle" value={0.25} text="90°" />
			<Slider label="Distance" value={0.25} text="25 px" />
			<Slider label="Blur" value={0.2} text="20 px" />
		</section>
	{:else}
		<section>
			<h5>Cursor</h5>
			{@render toggle('Show cursor', true)}
			<Slider label="Size" value={(1.5 - 0.5) / 3.5} text="1.5×" />
			<div class="row">
				<span>Style</span>
				<Segmented items={['Touch', 'Vector', 'System']} selected={2} />
			</div>
		</section>
		<section>
			<h5>Movement</h5>
			<Segmented items={SMOOTHING} stretch selected={SMOOTHING.indexOf(smoothing)} pressed={SMOOTHING.findIndex((l) => l.toLowerCase() === pressed)} />
			{#if smoothing !== 'Off'}<span class="label"><Icon name="angle-right" size={12} class="chevron" />Customize</span>{/if}
			<Slider label="Tilt" value={0.5} text="50%" />
		</section>
		<section>
			<h5>Visibility and looping</h5>
			{@render toggle('Hide when idle', false)}
			{@render toggle('Loop position at end', false)}
			{@render toggle('Freeze at end', false)}
		</section>
		<section>
			<h5>Clicks</h5>
			<Segmented items={['None', 'Circle', 'Ripple']} selected={1} stretch />
			{@render toggle('Click sounds', false)}
		</section>
	{/if}
</div>

<style>
	.inspector {
		position: absolute;
		top: 40px;
		right: 0;
		bottom: 0;
		width: 320px;
		overflow: hidden;
		padding: var(--panel-inset, 20px);
		background: var(--inspector);
		color: var(--text);
		font-size: var(--body-size, 13px);
	}

	section {
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: var(--gap-sibling, 8px);
	}

	section + section {
		margin-top: var(--gap-subgroup, 16px);
		box-shadow: inset 0 1px var(--separator);
		padding-top: var(--gap-subgroup, 16px);
	}

	section :global(.segmented span) {
		line-height: 16px;
		padding-inline: 5px;
	}

	section > :global(.segmented span) { flex-basis: auto; }
	.row :global(.segmented) { width: 172px; }
	.row :global(.segmented span) { flex: 1 0 auto; padding-inline: 3px; text-align: center; }
	section :global(.field) { width: 68px; line-height: 16px; }
	section :global(.row:has(.slider)) { height: var(--control-height, 30px); }

	h5 {
		margin: 0;
		font-size: var(--body-size, 13px);
		font-weight: 600;
		line-height: 16px;
	}

	.row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		min-height: var(--control-height, 30px);
	}

	.label {
		display: flex;
		align-items: center;
		gap: var(--gap-detail, 4px);
		min-height: var(--control-height, 30px);
	}

	.switch {
		position: relative;
		width: 34px;
		height: 20px;
		border-radius: 10px;
		background: var(--separator);
	}

	.switch span {
		position: absolute;
		top: 2px;
		left: 2px;
		width: 16px;
		height: 16px;
		border-radius: 50%;
		background: #fff;
		box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
	}

	.switch.on {
		background: var(--accent);
		box-shadow: inset 0 0 0 1px var(--accent-line);
	}

	.switch.on span {
		left: 16px;
		background: var(--on-accent);
	}

	.color {
		width: 172px;
		height: 30px;
		border-radius: 6px;
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
	}

	.combo {
		display: flex;
		align-items: center;
		justify-content: space-between;
		width: 172px;
		height: 30px;
		padding: 0 8px;
		border-radius: 6px;
		background: var(--control);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
		font-size: var(--body-size, 13px);
	}
</style>
