import { PUB_DISABLE_ALL_EXTERNAL_REQUESTS, PUB_ENV } from "$app/env/public";

// The app's display name. Change it here (and in static/manifest.json); translations
// take it through the {app} parameter, so messages/*.json need no edits.
export const APP_NAME = "Chrysalis";

// this fork's own source code
export const GITHUB_URL_SOURCE = "https://github.com/cedarRed123/VERT";
// the upstream project this fork is based on (AGPL-3.0)
export const GITHUB_URL_VERT = "https://github.com/VERT-sh/VERT";
export const GITHUB_URL_VERTD = "https://github.com/VERT-sh/vertd";
export const VERT_NAME =
	{
		development: `${APP_NAME} Local`,
		nightly: `${APP_NAME} Nightly`,
	}[PUB_ENV as string] ?? APP_NAME;
export const DEFAULT_FILENAME_FORMAT = `${APP_NAME}_%name%`;

// i'm not entirely sure this should be in consts.ts, but it is technically a constant as .env is static for VERT
export const DISABLE_ALL_EXTERNAL_REQUESTS =
	PUB_DISABLE_ALL_EXTERNAL_REQUESTS === "true";

export const GB = 1024 * 1024 * 1024;

export function conversionConcurrency(): number {
	const cores =
		typeof navigator !== "undefined"
			? navigator.hardwareConcurrency || 4
			: 4;
	return Math.max(1, cores - 1); // leave one core free just cause
}
