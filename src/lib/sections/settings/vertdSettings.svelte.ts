import { getVertdLimit } from "#lib/store/index.svelte";
import { error, log } from "#lib/util/logger.svelte";
import { writable } from "svelte/store";
import { Settings } from "./index.svelte";

export type VertdInner =
	{ type: "auto" } | { type: "eu" } | { type: "us" } | { type: "custom" };

export const getVertdCustomHeaders = (): Record<string, string> => {
	const raw = Settings.instance.settings.vertdCustomHeaders.trim();
	if (!raw) return {};

	const headers: Record<string, string> = {};

	for (const line of raw.split(/\r?\n/)) {
		const trimmed = line.trim();
		if (!trimmed) continue;

		const separatorIndex = trimmed.indexOf(":");
		if (separatorIndex <= 0) continue;

		const key = trimmed.slice(0, separatorIndex).trim();
		const value = trimmed.slice(separatorIndex + 1).trim();
		if (!key || !value) continue;

		headers[key] = value;
	}

	return headers;
};

export const vertdSizeLimit = writable(Number.POSITIVE_INFINITY);

export const normalizeVertdUrl = (value: string): string => {
	const trimmed = value.trim();
	if (!trimmed) throw new Error("No vertd server URL configured");
	try {
		// eslint-disable-next-line svelte/prefer-svelte-reactivity
		const url = new URL(
			/^[a-z][a-z\d+.-]*:\/\//i.test(trimmed)
				? trimmed
				: `https://${trimmed}`,
		);
		if (url.protocol !== "http:" && url.protocol !== "https:")
			throw new Error("vertd server URL must use HTTP or HTTPS");
		return url.href.replace(/\/+$/, "");
	} catch (err) {
		throw new Error(`Invalid vertd server URL: ${err}`);
	}
};

export class VertdInstance {
	public static instance = new VertdInstance();

	// this private copy has no public vertd servers: always use the configured URL.
	// "auto", "eu" and "us" are kept in the type so saved settings still parse.
	private inner = $state<VertdInner>({
		type: "custom",
	});

	public save() {
		localStorage.setItem("vertdInstance", JSON.stringify(this.inner));
	}

	public load() {
		const ls = localStorage.getItem("vertdInstance");

		if (!ls) return;
		const inner: VertdInner = JSON.parse(ls);
		this.inner = {
			...this.inner,
			...inner,
			// upstream's public servers are not used by this copy
			type: "custom",
		};
	}

	public innerData() {
		return this.inner;
	}

	public set(inner: VertdInner) {
		this.inner = inner;
		this.save();
	}

	public async url() {
		return normalizeVertdUrl(Settings.instance.settings.vertdURL);
	}
}

export function useVertdSizeLimit() {
	$effect(() => {
		let cancelled = false;

		const loadLimit = async () => {
			const apiUrl = await VertdInstance.instance.url();
			if (cancelled) return;

			const cacheKey = `vertd:size-limit:${apiUrl}`;
			const sessionStorageAvailable =
				typeof sessionStorage !== "undefined";

			let cachedLimit: number | null = null;

			if (sessionStorageAvailable) {
				try {
					const cached = sessionStorage.getItem(cacheKey);
					if (cached !== null) {
						const parsed = Number(cached);
						if (Number.isFinite(parsed) && parsed > 0) {
							cachedLimit = parsed;
						} else {
							sessionStorage.removeItem(cacheKey);
						}
					}
				} catch (e) {
					error(
						["vertd"],
						`failed to read vertd size limit from sessionStorage: ${e}`,
					);
				}
			}

			if (cachedLimit !== null) {
				log(
					["vertd"],
					`using cached vertd size limit: ${cachedLimit} bytes`,
				);
				vertdSizeLimit.set(cachedLimit);
				return;
			}

			const serverLimit = await getVertdLimit(apiUrl);
			const finalLimit = serverLimit ?? Number.POSITIVE_INFINITY;
			vertdSizeLimit.set(finalLimit);
			log(["vertd"], `fetched vertd size limit: ${finalLimit} bytes`);

			if (sessionStorageAvailable) {
				try {
					sessionStorage.setItem(cacheKey, finalLimit.toString());
				} catch (e) {
					error(
						["vertd"],
						`failed to cache vertd size limit in sessionStorage: ${e}`,
					);
				}
			}
		};

		void loadLimit().catch((err) => {
			if (cancelled) return;
			vertdSizeLimit.set(Number.POSITIVE_INFINITY);
			error(["vertd"], `failed to resolve vertd size limit: ${err}`);
		});

		return () => {
			cancelled = true;
		};
	});
}
