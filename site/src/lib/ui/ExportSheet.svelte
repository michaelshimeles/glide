<script lang="ts">
	import Icon from './Icon.svelte';
	import Segmented from './Segmented.svelte';

	type Props = {
		progress?: number | null;
		done?: boolean;
		pressed?: boolean;
		seconds?: number;
		estimate?: number;
		size?: number;
		speed?: number;
	};

	/**
	 * The editor's Export window: settings, then progress, then the result. The defaults match a
	 * 1080p H.264 export of the synthetic demo, which PERFORMANCE.md measures at about 4× real time.
	 */
	let { progress = null, done = false, pressed = false, seconds = 3.3, estimate = 2, size = 1.7, speed = 3.9 }: Props =
		$props();
</script>

{#snippet menu(value: string, width: number)}
	<span class="menu" style:width="{width}px">
		{value}
		<Icon name="angle-down" size={12} class="chevron" />
	</span>
{/snippet}

<div class="sheet">
	<div class="head">
		Export
		<Icon name="x" size={16} class="close" />
	</div>
	<div class="body">
		<div class="row"><span>Format</span><Segmented items={['GIF', 'MP4']} selected={1} /></div>
		<div class="row"><span>Resolution</span>{@render menu('1080p', 172)}</div>
		<div class="row"><span>Frame rate</span>{@render menu('60 fps', 172)}</div>
		<div class="row"><span>Quality</span>{@render menu('Social media', 172)}</div>
		<div class="row"><span>Codec</span><Segmented items={['H.264', 'HEVC', 'ProRes']} selected={0} /></div>
		<div class="row">
			<span>Fit to file size</span>
			<span class="toggle"><span></span></span>
		</div>
		<p class="caption">1604×1080 • {seconds.toFixed(1)} s • about {estimate} MB</p>

		{#if progress !== null && !done}
			<div class="progress">
				<span class="track"><span class="fill" style:width="{progress * 100}%"></span></span>
				<span class="percent">{Math.round(progress * 100)}%</span>
			</div>
			<p class="caption">
				{progress > 0.02 ? `${Math.max(1, Math.ceil(((1 - progress) * seconds) / speed))} s left` : '\u00a0'}
			</p>
			<div class="actions"><span class="button">Cancel</span></div>
		{:else}
			{#if done}
				<div class="done">
					<span class="ok"><Icon name="checkmark" size={16} />Exported</span>
					<p class="caption">Product tour.mp4 • 1604×1080 • {size.toFixed(1)} MB • {speed.toFixed(1)}× real time</p>
					<div class="actions start">
						<span class="button">Show in Finder</span>
						<span class="button">Copy</span>
						<span class="button">Open</span>
					</div>
				</div>
			{/if}
			<div class="actions"><span class={['primary', { pressed }]} data-target="go">Export</span></div>
		{/if}
	</div>
</div>

<style>
	.sheet {
		width: 380px;
		overflow: hidden;
		border-radius: 12px;
		background: var(--popover);
		box-shadow:
			0 0 0 1px var(--control-edge),
			0 24px 60px var(--drop);
		color: var(--text);
		font-size: var(--body-size, 13px);
	}

	.head {
		position: relative;
		display: grid;
		place-items: center;
		height: 34px;
		background: var(--popover-head);
		font-size: var(--body-size, 13px);
		font-weight: 600;
	}

	.head :global(.close) {
		position: absolute;
		top: 9px;
		right: 12px;
		color: var(--text);
	}

	.body {
		display: flex;
		flex-direction: column;
		gap: var(--gap-sibling, 8px);
		padding: var(--panel-inset, 20px);
	}

	.row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		min-height: var(--control-height, 30px);
	}

	.menu {
		display: flex;
		align-items: center;
		justify-content: space-between;
		height: var(--control-height, 30px);
		padding: 0 8px;
		border-radius: 6px;
		background: var(--control);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
		font-size: var(--body-size, 13px);
	}

	.toggle {
		position: relative;
		width: 32px;
		height: 18px;
		border-radius: 9px;
		background: var(--separator);
	}

	.toggle span {
		position: absolute;
		top: 2px;
		left: 2px;
		width: 14px;
		height: 14px;
		border-radius: 50%;
		background: #fff;
		box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
	}

	.caption {
		margin: 0;
		color: var(--secondary);
		font-size: var(--caption-size, 11px);
		line-height: 16px;
	}

	.progress {
		display: flex;
		align-items: center;
		gap: var(--gap-sibling, 8px);
		margin-top: var(--gap-sibling, 8px);
	}

	.track {
		flex: 1;
		height: 16px;
		overflow: hidden;
		border-radius: 5px;
		background: var(--field);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
	}

	.fill {
		display: block;
		height: 100%;
		background: var(--accent-line);
	}

	.percent {
		width: 34px;
		color: var(--secondary);
		font-size: var(--caption-size, 11px);
		text-align: right;
		font-variant-numeric: tabular-nums;
	}

	.done {
		display: flex;
		flex-direction: column;
		gap: var(--gap-sibling, 8px);
		margin-top: var(--gap-sibling, 8px);
	}

	.ok {
		display: flex;
		align-items: center;
		gap: var(--gap-detail, 4px);
		color: var(--done);
		font-weight: 600;
	}

	.actions {
		display: flex;
		justify-content: flex-end;
		gap: var(--gap-sibling, 8px);
		margin-top: var(--gap-sibling, 8px);
	}

	.actions.start {
		justify-content: flex-start;
	}

	.button,
	.primary {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-height: var(--control-height, 30px);
		padding: 4px 10px;
		border-radius: 6px;
		background: var(--control);
		box-shadow: inset 0 0 0 0.5px var(--control-edge);
		font-size: var(--body-size, 13px);
		line-height: 16px;
		white-space: nowrap;
	}

	.primary {
		padding: 4px 16px;
		background: var(--accent);
		box-shadow: inset 0 0 0 1px var(--accent-line);
		color: var(--on-accent);
		font-weight: 600;
		transition: filter 0.1s;
	}

	.primary.pressed {
		filter: brightness(0.82);
	}
</style>
