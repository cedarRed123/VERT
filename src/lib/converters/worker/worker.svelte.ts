import { PUB_WORKER_URL } from "$app/env/public";
import { VertFile } from "#lib/types";
import type {
	ConversionSettings,
	SettingCategories,
} from "#lib/types/conversion-settings";
import { Converter, FormatInfo } from "../converter.svelte";
import { applyPriorities } from "../priority";

/**
 * Conversions that run on the VERT worker (the Rust service in /worker).
 *
 * - Office spreadsheets, presentations and PDF, through LibreOffice and poppler.
 * - Video to MP4 with a target file size (the `targetMb` setting).
 *
 * The worker URL comes from PUB_WORKER_URL. The browser never sends the worker
 * token: the server in front of the worker adds it, so it stays off the client.
 */

export const WORKER_OFFICE_FORMATS = [
	"xls",
	"xlsx",
	"ods",
	"ppt",
	"pptx",
	"odp",
	"pdf",
	"doc",
	"docx",
	"odt",
	"rtf",
	"txt",
	"html",
	"csv",
];

// mp4 is listed once, as a full input+output format below. A second mp4 entry with
// toSupported=false would be found first and hide the worker for MP4 output.
export const WORKER_VIDEO_INPUTS = ["mov", "mkv", "webm", "avi", "m4v"];

export class WorkerConverter extends Converter {
	public name = "worker";

	public supportedFormats = applyPriorities(
		"worker",
		[
			...WORKER_OFFICE_FORMATS.map(
				(f) => new FormatInfo(f, true, true, true),
			),
			...WORKER_VIDEO_INPUTS.map((f) => new FormatInfo(f, true, false, true)),
			new FormatInfo("mp4", true, true, true),
			// PDF to image: outputs only. The worker never takes PNG or JPG as input.
			new FormatInfo("png", false, true, true),
			new FormatInfo("jpg", false, true, true),
		],
	);

	constructor() {
		super();
		this.status = "ready";
	}

	public async getAvailableSettings(
		input: VertFile,
	): Promise<SettingCategories> {
		const from = input.from.replace(".", "");
		if (from !== "mp4" && !WORKER_VIDEO_INPUTS.includes(from)) {
			return {};
		}
		return {
			worker: [
				{
					key: "targetMb",
					label: "Target size (MB)",
					type: "number",
					default: 0,
					min: 0,
					step: 0.1,
					description:
						"Compress the video to about this size. 0 keeps the default encode.",
				},
			],
		};
	}

	public async convert(
		input: VertFile,
		to: string,
		settings: ConversionSettings,
	): Promise<VertFile> {
		if (!PUB_WORKER_URL) {
			throw new Error("The worker is not configured (PUB_WORKER_URL).");
		}
		const outExt = to.replace(/^\./, "").toLowerCase();
		const base = PUB_WORKER_URL.replace(/\/$/, "");
		const form = new FormData();
		form.append("file", input.file, input.name);

		let url: string;
		const targetMb = Number(settings?.targetMb ?? 0);
		if (targetMb > 0) {
			if (outExt !== "mp4") {
				throw new Error("A target size only applies to MP4 output.");
			}
			url = `${base}/api/compress`;
			form.append("target_mb", String(targetMb));
		} else {
			url = `${base}/api/convert`;
			form.append("output", outExt);
		}

		const res = await fetch(url, { method: "POST", body: form });
		if (!res.ok) {
			const detail = await res.text().catch(() => "");
			throw new Error(
				`Worker failed (${res.status})${detail ? `: ${detail}` : ""}`,
			);
		}
		const blob = await res.blob();
		const stem = input.name.replace(/\.[^.]+$/, "");
		return new VertFile(new File([blob], `${stem}.${outExt}`), `.${outExt}`);
	}
}
