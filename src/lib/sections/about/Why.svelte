<script lang="ts">
	import Panel from "#lib/components/visual/Panel.svelte";
	import { MessageCircleQuestionMarkIcon } from "@lucide/svelte";
	import { m } from "#lib/paraglide/messages";
	import { link, sanitize } from "#lib/store/index.svelte";
	import { APP_NAME } from "#lib/util/consts";
</script>

<Panel class="flex flex-col gap-3 p-6">
	<h2 class="flex items-center text-2xl font-bold">
		<div class="mr-3 inline-block h-10 w-10 rounded-full bg-accent p-2">
			<MessageCircleQuestionMarkIcon color="black" />
		</div>
		{m["about.why.title"]({ app: APP_NAME })}
	</h2>
	<p class="text-lg font-normal">
		{@html sanitize(
			link(
				["privacy_link"],
				m["about.why.description"]({ app: APP_NAME }),
				["/privacy"],
			),
		)}
	</p>
</Panel>
