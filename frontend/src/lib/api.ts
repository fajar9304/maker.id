import { env } from '$env/dynamic/public';
import type {
	ApiErrorEnvelope,
	HealthResponse,
	PriceEstimateRequest,
	PriceEstimateResponse
} from '$lib/types/api';

// ponytail: ID template seed sampai katalog dimuat dinamis dari PostgreSQL | trigger: migrasi & seed tabel product_templates
export const EXHAUST_TEMPLATE_ID = '11111111-1111-1111-1111-111111111111';
export const ENGRAVING_TEMPLATE_ID = '22222222-2222-2222-2222-222222222222';

export function getApiBaseUrl(): string {
	return (env.PUBLIC_API_URL ?? '').trim().replace(/\/+$/, '');
}

async function parseErrorMessage(res: Response): Promise<string> {
	try {
		const data = (await res.json()) as ApiErrorEnvelope;
		if (data.error?.message) return data.error.message;
	} catch {
		// Non-JSON response body
	}
	return `HTTP ${res.status}`;
}

export async function fetchHealth(signal?: AbortSignal): Promise<HealthResponse | null> {
	const base = getApiBaseUrl();
	if (!base) return null;

	const res = await fetch(`${base}/health`, {
		method: 'GET',
		headers: { Accept: 'application/json' },
		signal
	});
	if (!res.ok) {
		throw new Error(await parseErrorMessage(res));
	}
	return (await res.json()) as HealthResponse;
}

export async function fetchPricingEstimate(
	payload: PriceEstimateRequest,
	signal?: AbortSignal
): Promise<PriceEstimateResponse | null> {
	const base = getApiBaseUrl();
	if (!base) return null;

	const res = await fetch(`${base}/api/v1/pricing/estimate`, {
		method: 'POST',
		headers: {
			'Content-Type': 'application/json',
			Accept: 'application/json'
		},
		body: JSON.stringify(payload),
		signal
	});
	if (!res.ok) {
		throw new Error(await parseErrorMessage(res));
	}
	return (await res.json()) as PriceEstimateResponse;
}
