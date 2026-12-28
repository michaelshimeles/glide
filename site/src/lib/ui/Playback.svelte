<script lang="ts">
	import Icon from './Icon.svelte';
	import { time } from './Timeline.svelte';

	type Props = {
		/** Elapsed playback time in milliseconds. */
		currentTime: number;
		/** Total playback time in milliseconds. */
		duration: number;
		playing?: boolean;
		looping?: boolean;
	};

	let { currentTime, duration, playing = false, looping = false }: Props = $props();
</script>

<div class="playback">
	<span class="clock">{time(currentTime)} / {time(duration)}</span>
	<span
		class="play"
		data-target="play"
		title="{playing ? 'Pause' : 'Play'} (Space)"
		aria-label={playing ? 'Pause' : 'Play'}
	>
		<Icon name={playing ? 'pause' : 'play'} size={16} />
	</span>
	<span class={['loop', { on: looping }]} title="Loop playback (L)" aria-label="Loop playback">
		<Icon name={looping ? 'checkmark' : 'arrows-rotate-clockwise'} size={16} />Loop
	</span>
</div>

<style>
	.playback {
		display: grid;
		grid-template-columns: minmax(0, 1fr) var(--control-height, 30px) minmax(0, 1fr);
		align-items: center;
		width: 100%;
		height: var(--control-height, 30px);
		color: var(--text);
		font-family: var(--ui);
		font-size: var(--body-size, 13px);
	}

	.clock {
		grid-column: 1;
		grid-row: 1;
		justify-self: end;
		margin-right: var(--gap-subgroup, 16px);
		color: var(--secondary);
		font-variant-numeric: tabular-nums;
		white-space: nowrap;
	}

	.play {
		grid-column: 2;
		grid-row: 1;
		display: grid;
		place-items: center;
		width: var(--control-height, 30px);
		height: var(--control-height, 30px);
		border-radius: 50%;
		background: var(--text);
		color: var(--sidebar);
	}

	.loop {
		grid-column: 3;
		grid-row: 1;
		display: flex;
		align-items: center;
		justify-self: start;
		gap: var(--gap-detail, 4px);
		height: var(--control-height, 30px);
		margin-left: var(--gap-sibling, 8px);
		padding: 0 8px;
		border-radius: 6px;
		color: var(--secondary);
		white-space: nowrap;
	}

	.loop.on {
		background: color-mix(in srgb, var(--text) 12%, transparent);
		color: var(--text);
	}
</style>
