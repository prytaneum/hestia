import { getLocale } from '@/paraglide/runtime.js';

const LANGUAGES = [
  'ar_sa',
  'bg_bg',
  'ca_es',
  'cs_cz',
  'da_dk',
  'de_de',
  'el_gr',
  'en_au',
  'en_ca',
  'en_gb',
  'en_us',
  'es_ar',
  'es_es',
  'es_mx',
  'et_ee',
  'fa_ir',
  'fi_fi',
  'fil_ph',
  'fr_ca',
  'fr_fr',
  'he_il',
  'hi_in',
  'hr_hr',
  'hu_hu',
  'id_id',
  'is_is',
  'it_it',
  'ja_jp',
  'ko_kr',
  'lt_lt',
  'lv_lv',
  'ms_my',
  'nl_nl',
  'no_no',
  'pl_pl',
  'pt_br',
  'pt_pt',
  'ro_ro',
  'ru_ru',
  'sk_sk',
  'sl_si',
  'sr_sp',
  'sv_se',
  'th_th',
  'tr_tr',
  'uk_ua',
  'vi_vn',
  'zh_cn',
  'zh_hk',
  'zh_tw',
];

export function languageOptions(current: string) {
  const names = new Intl.DisplayNames(getLocale(), {
    type: 'language',
    fallback: 'none',
  });
  const codes = LANGUAGES.includes(current)
    ? LANGUAGES
    : [current, ...LANGUAGES];
  return codes
    .map((value) => ({ value, label: languageName(names, value) }))
    .sort((a, b) => a.label.localeCompare(b.label));
}

function languageName(names: Intl.DisplayNames, code: string) {
  try {
    return names.of(code.replace('_', '-')) ?? code;
  } catch {
    return code;
  }
}
