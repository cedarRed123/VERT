<script lang="ts">
	import * as About from "#lib/sections/about";
	import { InfoIcon } from "@lucide/svelte";
	import avatarNullptr from "#lib/assets/avatars/nullptr.jpg";
	import avatarLiam from "#lib/assets/avatars/liam.jpg";
	import avatarJovannMC from "#lib/assets/avatars/jovannmc.jpg";
	import avatarRealmy from "#lib/assets/avatars/realmy.jpg";
	import avatarAzurejelly from "#lib/assets/avatars/azurejelly.jpg";
	import { m } from "#lib/paraglide/messages";
	interface Contributor {
		name: string;
		github: string;
		avatar: string;
		role?: string;
	}

	const mainContribs: Contributor[] = [
		{
			name: "nullptr",
			github: "https://github.com/not-nullptr",
			role: m["about.credits.roles.maddie"](),
			avatar: avatarNullptr,
		},
		{
			name: "JovannMC // Maya",
			github: "https://github.com/JovannMC",
			role: m["about.credits.roles.maya"](),
			avatar: avatarJovannMC,
		},
		{
			name: "Eva",
			github: "https://eva.pink",
			role: m["about.credits.roles.eva"](),
			avatar: "https://avatars.githubusercontent.com/u/110857998?v=4", //// wanted to keep pfp up-to-date
		},
		{
			name: "Liam",
			github: "https://x.com/z2rMC",
			role: m["about.credits.roles.liam"](),
			avatar: avatarLiam,
		},
	];

	const notableContribs: Contributor[] = [
		{
			name: "azurejelly",
			github: "https://github.com/azurejelly",
			role: m["about.credits.roles.azure"](),
			avatar: avatarAzurejelly,
		},
		{
			name: "Realmy",
			github: "https://github.com/RealmyTheMan",
			role: m["about.credits.roles.realmy"](),
			avatar: avatarRealmy,
		},
	];
</script>

<div class="flex h-full flex-col items-center">
	<h1 class="mb-6 hidden text-[40px] leading-[72px] tracking-tight md:block">
		<InfoIcon size="40" class="-mt-2 mr-2 inline-block" />
		{m["about.title"]()}
	</h1>

	<div
		class="flex w-full max-w-[1280px] flex-col gap-4 p-4 md:flex-row md:px-4 md:py-0"
	>
		<!-- Why & Resources -->
		<div class="flex flex-1 flex-col gap-4">
			<About.Why />
			<About.Resources />
		</div>

		<!-- Credits -->
		<div class="flex flex-1 flex-col gap-4">
			<About.Credits {mainContribs} {notableContribs} />
		</div>
	</div>
</div>
