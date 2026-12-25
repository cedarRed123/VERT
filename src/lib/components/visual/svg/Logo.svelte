<script lang="ts">
	import { APP_NAME } from "#lib/util/consts";
</script>

<!-- the app mark (one-colour version of static/brand/chrysalis-mark.svg) and name -->
<span
	class="flex h-full w-full items-center justify-center gap-1.5 text-on-accent"
>
	<svg
		viewBox="0 0 64 64"
		class="h-full w-auto shrink-0"
		aria-hidden="true"
		xmlns="http://www.w3.org/2000/svg"
	>
		<path
			d="M32 2V12"
			stroke="currentColor"
			stroke-width="4"
			stroke-linecap="round"
		/>
		<path
			d="M32 11C38.5 11 44.5 16.5 46 26.5C47.5 37.5 43 50 34.2 60.2C33 61.4 31 61.4 29.8 60.2C21 50 16.5 37.5 18 26.5C19.5 16.5 25.5 11 32 11Z"
			fill="currentColor"
		/>
		<path
			d="M19.2 26.6Q32 33.6 44.8 26.6"
			fill="none"
			stroke="var(--accent-gold)"
			stroke-width="4"
			stroke-linecap="round"
		/>
		<circle cx="38.5" cy="40" r="2.4" fill="var(--accent-gold)" />
		<circle cx="39.5" cy="48" r="2" fill="var(--accent-gold)" />
	</svg>
	<span class="font-display text-[17px] leading-none tracking-tight">
		{APP_NAME}
	</span>
</span>
