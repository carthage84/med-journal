import { getSystemDateFormat, type SystemDateFormatInfo } from './alarmPlugin';

let systemDateFormat = $state<SystemDateFormatInfo | null>(null);

export function getSystemDateFormatState(): SystemDateFormatInfo | null {
  return systemDateFormat;
}

export async function refreshSystemDateFormat(): Promise<SystemDateFormatInfo | null> {
  const info = await getSystemDateFormat();
  if (info) {
    systemDateFormat = info;
  }
  return info;
}
