import { spawnSync } from 'node:child_process';

export const BUILDER_IMAGE = process.env.FAIRMIXES_BUILDER_IMAGE ?? 'fairmixes-builder:dev';
export const WEB_IMAGE = process.env.FAIRMIXES_WEB_IMAGE ?? 'fairmixes-web:dev';

export function docker(args, options = {}) {
  const result = spawnSync('docker', args, {
    encoding: 'utf8',
    maxBuffer: 256 * 1024 * 1024,
    ...options
  });
  if (result.error) throw result.error;
  return { code: result.status, stdout: result.stdout, stderr: result.stderr };
}

export function dockerOk(args, options) {
  const result = docker(args, options);
  if (result.code !== 0) {
    throw new Error(`docker ${args.join(' ')} exited ${result.code}\n${result.stderr}`);
  }
  return result;
}

// The identity the host files belong to, so a bind-mounted temp dir stays writable on Linux CI.
// Docker Desktop on Windows has no uid and does not need one.
export const hostUser = typeof process.getuid === 'function'
  ? ['--user', `${process.getuid()}:${process.getgid()}`]
  : [];
