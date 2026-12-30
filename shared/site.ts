// Where Warren lives. A fork with a server of its own changes these.
export const SITE = {
  name: 'Warren',
  domain: 'warren.watsocial.net',
  url: 'https://warren.watsocial.net',
  /** where people write to: the app shows the same (engine/core/src/app/account.rs, CONTACT) */
  contact: 'warren@coldter.com',
  /** other addresses that lead to the same place: links written with them are Warren's own */
  aliases: ['watsocial.net', 'www.watsocial.net'] as readonly string[],
};
