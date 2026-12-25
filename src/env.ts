import { defineEnvVars } from "@sveltejs/kit/env";

export const variables = defineEnvVars({
	PUB_HOSTNAME: {
		public: true,
		static: true,
		description: "Unused: analytics are removed in this copy.",
	},
	PUB_PLAUSIBLE_URL: {
		public: true,
		static: true,
		description: "Unused: analytics are removed in this copy.",
	},
	PUB_ENV: {
		public: true,
		static: true,
		description:
			'Application environment: "production", "development", or "nightly".',
	},
	PUB_VERTD_URL: {
		public: true,
		static: true,
		description:
			"URL of your own vertd daemon for server video conversion (empty: none).",
	},
	PUB_DISABLE_ALL_EXTERNAL_REQUESTS: {
		public: true,
		static: true,
		description:
			"Set to true to disable all external requests (vertd, Stripe, Plausible, etc.).",
	},
	PUB_DISABLE_FAILURE_BLOCKS: {
		public: true,
		static: true,
		description:
			"Set to true to disable blocking video conversions of a file after repeated failures.",
	},
	PUB_WORKER_URL: {
		public: true,
		static: true,
		description:
			"Base URL of the conversion worker (office, PDF and target-size video). Leave empty to turn the worker off.",
	},
	PUB_DONATION_URL: {
		public: true,
		static: true,
		description:
			"Unused: the upstream donation page is removed in this copy.",
	},
	PUB_STRIPE_KEY: {
		public: true,
		static: true,
		description:
			"Unused: the upstream donation page is removed in this copy.",
	},
});
