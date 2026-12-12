import { describe, expect, it } from 'vitest';

import { attachmentName, fileSize, seconds } from './export-format';

describe('03 Gate header exports · result panel', () => {
  it('formats the file size as legacy', () => {
    expect(fileSize(512)).toEqual({ key: 'bytes', n: '512' });
    expect(fileSize(1024)).toEqual({ key: 'kilobytes', n: '1' });
    expect(fileSize(1536)).toEqual({ key: 'kilobytes', n: '2' });
    expect(fileSize(1024 * 1024 * 1.25)).toEqual({
      key: 'megabytes',
      n: '1,3',
    });
  });

  it('formats seconds with a comma', () => {
    expect(seconds(412)).toBe('0,4');
    expect(seconds(2080)).toBe('2,1');
  });

  it('reads the file name of the attachment', () => {
    expect(
      attachmentName(
        'attachment; filename="guru-project-test-all.json"',
        'x.json',
      ),
    ).toBe('guru-project-test-all.json');
    expect(attachmentName(null, 'x.json')).toBe('x.json');
  });
});
