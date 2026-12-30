/** The years a page can wear, the oldest first. Written out, so that no Worker opens the crate's whole list (4 ms) just to start; a test holds
 *  it to the crate's own (engine/page/names.json). Whoever lists the years on the server takes them from here. */
export const YEARS = ['1998', '2001', '2004', '2007', '2008', '2009', '2011', '2014', '2016', '2020', '2022', '2023', '2024'] as const;
export type YearId = (typeof YEARS)[number];
/** from which year to which, for a sentence about all of them */
export const [FIRST, LAST] = [YEARS[0], YEARS[YEARS.length - 1]!] as const;
