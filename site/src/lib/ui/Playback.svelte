<script lang="ts">
	import { time } from './Timeline.svelte';

	let { currentTime, duration }: { currentTime: number; duration: number } = $props();
</script>

<div class="clock">{time(currentTime)} <span>/ {time(duration)}</span></div>

<style>
	.clock {
		color: var(--text);
		font-size: var(--body-size, 13px);
		font-variant-numeric: tabular-nums;
		line-height: 24px;
		text-align: center;
	}

	span { color: var(--secondary); }
</style>
