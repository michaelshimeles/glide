<script lang="ts">
	import Icon from './Icon.svelte';
</script>

<span class="lights" aria-hidden="true">
	<Icon name="circle" size={12} class="light close" />
	<Icon name="circle" size={12} class="light minimize" />
	<Icon name="circle" size={12} class="light zoom" />
</span>

<style>
	.lights {
		position: absolute;
		top: 14px;
		left: 14px;
		display: flex;
		gap: var(--gap-sibling, 8px);
	}

	.lights :global(.light) {
		width: 12px;
		height: 12px;
		border-radius: 50%;
		box-shadow: inset 0 0 0 0.5px rgba(0, 0, 0, 0.18);
	}

	.lights :global(.close) {
		color: #ff5f57;
	}

	.lights :global(.minimize) {
		color: #febc2e;
	}

	.lights :global(.zoom) {
		color: #28c840;
	}
</style>
