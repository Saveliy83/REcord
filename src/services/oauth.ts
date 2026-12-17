import { invoke } from '@tauri-apps/api/core';

const authorizationEndpoint = 'https://discord.com/oauth2/authorize';
const redirectUri = 'http://127.0.0.1:1420/oauth/callback';

export interface OAuthTokenResponse {
  access_token: string;
  token_type: string;
  expires_in: number;
  refresh_token?: string;
  scope: string;
}

function toBase64Url(bytes: Uint8Array): string {
  let binary = '';
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/g, '');
}

async function sha256(value: string): Promise<ArrayBuffer> {
  return crypto.subtle.digest('SHA-256', new TextEncoder().encode(value));
}

export async function createPkceRequest(clientId: string): Promise<{ url: string; verifier: string; state: string }> {
  const bytes = crypto.getRandomValues(new Uint8Array(32));
  const verifier = toBase64Url(bytes);
  const challenge = toBase64Url(new Uint8Array(await sha256(verifier)));
  const state = toBase64Url(crypto.getRandomValues(new Uint8Array(32)));
  const params = new URLSearchParams({ client_id: clientId, response_type: 'code', redirect_uri: redirectUri, scope: 'identify guilds', state, code_challenge: challenge, code_challenge_method: 'S256' });
  return { url: `${authorizationEndpoint}?${params}`, verifier, state };
}

export function parseCallback(value: string, expectedState: string): { code: string } {
  const url = new URL(value);
  if (url.searchParams.get('state') !== expectedState) throw new Error('OAuth state validation failed');
  const code = url.searchParams.get('code');
  if (!code) throw new Error('Authorization code is missing');
  return { code };
}

export async function exchangePkceCode(clientId: string, code: string, verifier: string): Promise<OAuthTokenResponse> {
  return invoke<OAuthTokenResponse>('oauth_exchange_code', { request: { client_id: clientId, code, code_verifier: verifier, redirect_uri: redirectUri } });
}

export { redirectUri };
