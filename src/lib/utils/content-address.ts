/**
 * Whether it is the address that Android gives to a chosen file instead of its path. It means
 * nothing to the user.
 */
export function isContentAddress(path: string): boolean {
  return path.startsWith('content://');
}
