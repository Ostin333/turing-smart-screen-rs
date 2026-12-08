// SPDX-License-Identifier: GPL-3.0-or-later

pub struct LocalePatterns {
    pub tag: &'static str,
    pub date: [&'static str; 4],
    pub time: [&'static str; 4],
}

pub const LOCALE_PATTERNS: &[LocalePatterns] = &[
    LocalePatterns {
        tag: "en_US",
        date: ["M/d/yy", "MMM d, y", "MMMM d, y", "EEEE, MMMM d, y"],
        time: ["h:mm\u{202f}a", "h:mm:ss\u{202f}a", "h:mm:ss\u{202f}a z", "h:mm:ss\u{202f}a zzzz"],
    },
    LocalePatterns {
        tag: "en_GB",
        date: ["dd/MM/y", "d MMM y", "d MMMM y", "EEEE, d MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "de",
        date: ["dd.MM.yy", "dd.MM.y", "d. MMMM y", "EEEE, d. MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "fr",
        date: ["dd/MM/y", "d MMM y", "d MMMM y", "EEEE d MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "es",
        date: ["d/M/yy", "d MMM y", "d 'de' MMMM 'de' y", "EEEE, d 'de' MMMM 'de' y"],
        time: ["H:mm", "H:mm:ss", "H:mm:ss z", "H:mm:ss (zzzz)"],
    },
    LocalePatterns {
        tag: "it",
        date: ["dd/MM/yy", "d MMM y", "d MMMM y", "EEEE d MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "pt",
        date: ["dd/MM/y", "d 'de' MMM 'de' y", "d 'de' MMMM 'de' y", "EEEE, d 'de' MMMM 'de' y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "pt_PT",
        date: ["dd/MM/yy", "dd/MM/y", "d 'de' MMMM 'de' y", "EEEE, d 'de' MMMM 'de' y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "nl",
        date: ["dd-MM-y", "d MMM y", "d MMMM y", "EEEE d MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "pl",
        date: ["d.MM.y", "d MMM y", "d MMMM y", "EEEE, d MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "uk",
        date: ["dd.MM.yy", "d MMM y\u{202f}'\u{440}'.", "d MMMM y\u{202f}'\u{440}'.", "EEEE, d MMMM y\u{202f}'\u{440}'."],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "ru",
        date: ["dd.MM.y", "d MMM y\u{202f}'\u{433}'.", "d MMMM y\u{202f}'\u{433}'.", "EEEE, d MMMM y\u{202f}'\u{433}'."],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "cs",
        date: ["dd.MM.yy", "d. M. y", "d. MMMM y", "EEEE d. MMMM y"],
        time: ["H:mm", "H:mm:ss", "H:mm:ss z", "H:mm:ss, zzzz"],
    },
    LocalePatterns {
        tag: "sk",
        date: ["d. M. y", "d. M. y", "d. MMMM y", "EEEE d. MMMM y"],
        time: ["H:mm", "H:mm:ss", "H:mm:ss z", "H:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "sv",
        date: ["y-MM-dd", "d MMM y", "d MMMM y", "EEEE d MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "da",
        date: ["dd.MM.y", "d. MMM y", "d. MMMM y", "EEEE 'den' d. MMMM y"],
        time: ["HH.mm", "HH.mm.ss", "HH.mm.ss z", "HH.mm.ss zzzz"],
    },
    LocalePatterns {
        tag: "nb",
        date: ["dd.MM.y", "d. MMM y", "d. MMMM y", "EEEE d. MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "fi",
        date: ["d.M.y", "d.M.y", "d. MMMM y", "cccc d. MMMM y"],
        time: ["H.mm", "H.mm.ss", "H.mm.ss z", "H.mm.ss zzzz"],
    },
    LocalePatterns {
        tag: "tr",
        date: ["d.MM.y", "d MMM y", "d MMMM y", "d MMMM y EEEE"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "hu",
        date: ["y. MM. dd.", "y. MMM d.", "y. MMMM d.", "y. MMMM d., EEEE"],
        time: ["H:mm", "H:mm:ss", "H:mm:ss z", "H:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "ro",
        date: ["dd.MM.y", "d MMM y", "d MMMM y", "EEEE, d MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "bg",
        date: ["d.MM.yy\u{202f}'\u{433}'.", "d.MM.y\u{202f}'\u{433}'.", "d MMMM y\u{202f}'\u{433}'.", "EEEE, d MMMM y\u{202f}'\u{433}'."],
        time: ["H:mm", "H:mm:ss", "H:mm:ss '\u{447}'. z", "H:mm:ss '\u{447}'. zzzz"],
    },
    LocalePatterns {
        tag: "el",
        date: ["d/M/yy", "d MMM y", "d MMMM y", "EEEE d MMMM y"],
        time: ["h:mm\u{202f}a", "h:mm:ss\u{202f}a", "h:mm:ss\u{202f}a z", "h:mm:ss\u{202f}a zzzz"],
    },
    LocalePatterns {
        tag: "ja",
        date: ["y/MM/dd", "y/MM/dd", "y\u{5e74}M\u{6708}d\u{65e5}", "y\u{5e74}M\u{6708}d\u{65e5}EEEE"],
        time: ["H:mm", "H:mm:ss", "H:mm:ss z", "H\u{6642}mm\u{5206}ss\u{79d2} zzzz"],
    },
    LocalePatterns {
        tag: "zh",
        date: ["y/M/d", "y\u{5e74}M\u{6708}d\u{65e5}", "y\u{5e74}M\u{6708}d\u{65e5}", "y\u{5e74}M\u{6708}d\u{65e5}EEEE"],
        time: ["HH:mm", "HH:mm:ss", "z HH:mm:ss", "zzzz HH:mm:ss"],
    },
    LocalePatterns {
        tag: "ko",
        date: ["yy. M. d.", "y. M. d.", "y\u{b144} MMMM d\u{c77c}", "y\u{b144} MMMM d\u{c77c} EEEE"],
        time: ["a h:mm", "a h:mm:ss", "a h\u{c2dc} m\u{bd84} s\u{cd08} z", "a h\u{c2dc} m\u{bd84} s\u{cd08} zzzz"],
    },
    LocalePatterns {
        tag: "he",
        date: ["d.M.y", "d \u{5d1}MMM y", "d \u{5d1}MMMM y", "EEEE, d \u{5d1}MMMM y"],
        time: ["H:mm", "H:mm:ss", "H:mm:ss z", "H:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "ar",
        date: ["d\u{200f}/M\u{200f}/y", "dd\u{200f}/MM\u{200f}/y", "d MMMM y", "EEEE\u{60c} d MMMM y"],
        time: ["h:mm a", "h:mm:ss a", "h:mm:ss a z", "h:mm:ss a zzzz"],
    },
    LocalePatterns {
        tag: "id",
        date: ["dd/MM/yy", "d MMM y", "d MMMM y", "EEEE, dd MMMM y"],
        time: ["HH.mm", "HH.mm.ss", "HH.mm.ss z", "HH.mm.ss zzzz"],
    },
    LocalePatterns {
        tag: "vi",
        date: ["d/M/yy", "d MMM, y", "d MMMM, y", "EEEE, d MMMM, y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "th",
        date: ["d/M/yy", "d MMM y", "d MMMM G y", "EEEE\u{e17}\u{e35}\u{e48} d MMMM G y"],
        time: ["HH:mm", "HH:mm:ss", "H \u{e19}\u{e32}\u{e2c}\u{e34}\u{e01}\u{e32} mm \u{e19}\u{e32}\u{e17}\u{e35} ss \u{e27}\u{e34}\u{e19}\u{e32}\u{e17}\u{e35} z", "H \u{e19}\u{e32}\u{e2c}\u{e34}\u{e01}\u{e32} mm \u{e19}\u{e32}\u{e17}\u{e35} ss \u{e27}\u{e34}\u{e19}\u{e32}\u{e17}\u{e35} zzzz"],
    },
    LocalePatterns {
        tag: "hr",
        date: ["dd. MM. y.", "d. MMM y.", "d. MMMM y.", "EEEE, d. MMMM y."],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss (zzzz)"],
    },
    LocalePatterns {
        tag: "sl",
        date: ["d. M. yy", "d. MMM y", "d. MMMM y", "EEEE, d. MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "sr",
        date: ["d. M. y.", "d. M. y.", "d. MMMM y.", "EEEE, d. MMMM y."],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "lt",
        date: ["y-MM-dd", "y-MM-dd", "y 'm'. MMMM d 'd'.", "y 'm'. MMMM d 'd'., EEEE"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "lv",
        date: ["dd.MM.yy", "y. 'gada' d. MMM", "y. 'gada' d. MMMM", "EEEE, y. 'gada' d. MMMM"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
    LocalePatterns {
        tag: "et",
        date: ["dd.MM.yy", "d. MMM y", "d. MMMM y", "EEEE, d. MMMM y"],
        time: ["HH:mm", "HH:mm:ss", "HH:mm:ss z", "HH:mm:ss zzzz"],
    },
];
