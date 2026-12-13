use crate::game::GameId;

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/morrowind/__init__.py#L125>
const TES3_OFFICIAL_PLUGINS: [&str; 3] = ["bloodmoon.esm", "morrowind.esm", "tribunal.esm"];

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/oblivion/__init__.py#L266>
const TES4_OFFICIAL_PLUGINS: [&str; 16] = [
    "dlcbattlehorncastle.esp",
    "dlcfrostcrag.esp",
    "dlchorsearmor.esp",
    "dlcmehrunesrazor.esp",
    "dlcorrery.esp",
    "dlcshiveringisles.esp",
    "dlcspelltomes.esp",
    "dlcthievesden.esp",
    "dlcvilelair.esp",
    "knights.esp",
    "oblivion.esm",
    "oblivion_1.1b.esm",
    "oblivion_1.1.esm",
    "oblivion_gbr si.esm",
    "oblivion_goty non-si.esm",
    "oblivion_si.esm",
];

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/skyrim/__init__.py#L277>
const TES5_OFFICIAL_PLUGINS: [&str; 8] = [
    "dawnguard.esm",
    "dragonborn.esm",
    "hearthfires.esm",
    "highrestexturepack01.esp",
    "highrestexturepack02.esp",
    "highrestexturepack03.esp",
    "skyrim.esm",
    "update.esm",
];

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/skyrimse/__init__.py#L104>
const TES5SE_OFFICIAL_PLUGINS: [&str; 80] = [
    "skyrim.esm",
    "update.esm",
    "dawnguard.esm",
    "dragonborn.esm",
    "hearthfires.esm",
    "ccafdsse001-dwesanctuary.esm",
    "ccasvsse001-almsivi.esm",
    "ccbgssse001-fish.esm",
    "ccbgssse002-exoticarrows.esl",
    "ccbgssse003-zombies.esl",
    "ccbgssse004-ruinsedge.esl",
    "ccbgssse005-goldbrand.esl",
    "ccbgssse006-stendarshammer.esl",
    "ccbgssse007-chrysamere.esl",
    "ccbgssse008-wraithguard.esl",
    "ccbgssse010-petdwarvenarmoredmudcrab.esl",
    "ccbgssse011-hrsarmrelvn.esl",
    "ccbgssse012-hrsarmrstl.esl",
    "ccbgssse013-dawnfang.esl",
    "ccbgssse014-spellpack01.esl",
    "ccbgssse016-umbra.esm",
    "ccbgssse018-shadowrend.esl",
    "ccbgssse019-staffofsheogorath.esl",
    "ccbgssse020-graycowl.esl",
    "ccbgssse021-lordsmail.esl",
    "ccbgssse025-advdsgs.esm",
    "ccbgssse031-advcyrus.esm",
    "ccbgssse034-mntuni.esl",
    "ccbgssse035-petnhound.esl",
    "ccbgssse036-petbwolf.esl",
    "ccbgssse037-curios.esl",
    "ccbgssse038-bowofshadows.esl",
    "ccbgssse040-advobgobs.esl",
    "ccbgssse041-netchleather.esl",
    "ccbgssse043-crosselv.esl",
    "ccbgssse045-hasedoki.esl",
    "ccbgssse050-ba_daedric.esl",
    "ccbgssse051-ba_daedricmail.esl",
    "ccbgssse052-ba_iron.esl",
    "ccbgssse053-ba_leather.esl",
    "ccbgssse054-ba_orcish.esl",
    "ccbgssse055-ba_orcishscaled.esl",
    "ccbgssse056-ba_silver.esl",
    "ccbgssse057-ba_stalhrim.esl",
    "ccbgssse058-ba_steel.esl",
    "ccbgssse059-ba_dragonplate.esl",
    "ccbgssse060-ba_dragonscale.esl",
    "ccbgssse061-ba_dwarven.esl",
    "ccbgssse062-ba_dwarvenmail.esl",
    "ccbgssse063-ba_ebony.esl",
    "ccbgssse064-ba_elven.esl",
    "ccbgssse066-staves.esl",
    "ccbgssse067-daedinv.esm",
    "ccbgssse068-bloodfall.esl",
    "ccbgssse069-contest.esl",
    "cccbhsse001-gaunt.esl",
    "ccedhsse001-norjewel.esl",
    "ccedhsse002-splkntset.esl",
    "ccedhsse003-redguard.esl",
    "cceejsse001-hstead.esm",
    "cceejsse002-tower.esl",
    "cceejsse003-hollow.esl",
    "cceejsse004-hall.esl",
    "cceejsse005-cave.esm",
    "ccffbsse001-imperialdragon.esl",
    "ccffbsse002-crossbowpack.esl",
    "ccfsvsse001-backpacks.esl",
    "cckrtsse001_altar.esl",
    "ccmtysse001-knightsofthenine.esl",
    "ccmtysse002-ve.esl",
    "ccpewsse002-armsofchaos.esl",
    "ccqdrsse001-survivalmode.esl",
    "ccqdrsse002-firewood.esl",
    "ccrmssse001-necrohouse.esl",
    "cctwbsse001-puzzledungeon.esm",
    "ccvsvsse001-winter.esl",
    "ccvsvsse002-pets.esl",
    "ccvsvsse003-necroarts.esl",
    "ccvsvsse004-beafarmer.esl",
    "_ResourcePack.esl",
];

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/skyrimvr/__init__.py#L70>
const TES5VR_OFFICIAL_PLUGINS: [&str; 79] = [
    "skyrim.esm",
    "update.esm",
    "dawnguard.esm",
    "dragonborn.esm",
    "hearthfires.esm",
    "ccafdsse001-dwesanctuary.esm",
    "ccasvsse001-almsivi.esm",
    "ccbgssse001-fish.esm",
    "ccbgssse002-exoticarrows.esl",
    "ccbgssse003-zombies.esl",
    "ccbgssse004-ruinsedge.esl",
    "ccbgssse005-goldbrand.esl",
    "ccbgssse006-stendarshammer.esl",
    "ccbgssse007-chrysamere.esl",
    "ccbgssse008-wraithguard.esl",
    "ccbgssse010-petdwarvenarmoredmudcrab.esl",
    "ccbgssse011-hrsarmrelvn.esl",
    "ccbgssse012-hrsarmrstl.esl",
    "ccbgssse013-dawnfang.esl",
    "ccbgssse014-spellpack01.esl",
    "ccbgssse016-umbra.esm",
    "ccbgssse018-shadowrend.esl",
    "ccbgssse019-staffofsheogorath.esl",
    "ccbgssse020-graycowl.esl",
    "ccbgssse021-lordsmail.esl",
    "ccbgssse025-advdsgs.esm",
    "ccbgssse031-advcyrus.esm",
    "ccbgssse034-mntuni.esl",
    "ccbgssse035-petnhound.esl",
    "ccbgssse036-petbwolf.esl",
    "ccbgssse037-curios.esl",
    "ccbgssse038-bowofshadows.esl",
    "ccbgssse040-advobgobs.esl",
    "ccbgssse041-netchleather.esl",
    "ccbgssse043-crosselv.esl",
    "ccbgssse045-hasedoki.esl",
    "ccbgssse050-ba_daedric.esl",
    "ccbgssse051-ba_daedricmail.esl",
    "ccbgssse052-ba_iron.esl",
    "ccbgssse053-ba_leather.esl",
    "ccbgssse054-ba_orcish.esl",
    "ccbgssse055-ba_orcishscaled.esl",
    "ccbgssse056-ba_silver.esl",
    "ccbgssse057-ba_stalhrim.esl",
    "ccbgssse058-ba_steel.esl",
    "ccbgssse059-ba_dragonplate.esl",
    "ccbgssse060-ba_dragonscale.esl",
    "ccbgssse061-ba_dwarven.esl",
    "ccbgssse062-ba_dwarvenmail.esl",
    "ccbgssse063-ba_ebony.esl",
    "ccbgssse064-ba_elven.esl",
    "ccbgssse066-staves.esl",
    "ccbgssse067-daedinv.esm",
    "ccbgssse068-bloodfall.esl",
    "ccbgssse069-contest.esl",
    "cccbhsse001-gaunt.esl",
    "ccedhsse001-norjewel.esl",
    "ccedhsse002-splkntset.esl",
    "ccedhsse003-redguard.esl",
    "cceejsse001-hstead.esm",
    "cceejsse002-tower.esl",
    "cceejsse003-hollow.esl",
    "cceejsse004-hall.esl",
    "cceejsse005-cave.esm",
    "ccffbsse001-imperialdragon.esl",
    "ccffbsse002-crossbowpack.esl",
    "ccfsvsse001-backpacks.esl",
    "cckrtsse001_altar.esl",
    "ccmtysse001-knightsofthenine.esl",
    "ccmtysse002-ve.esl",
    "ccpewsse002-armsofchaos.esl",
    "ccqdrsse001-survivalmode.esl",
    "ccqdrsse002-firewood.esl",
    "ccrmssse001-necrohouse.esl",
    "cctwbsse001-puzzledungeon.esm",
    "ccvsvsse001-winter.esl",
    "ccvsvsse002-pets.esl",
    "ccvsvsse003-necroarts.esl",
    "ccvsvsse004-beafarmer.esl",
];

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/nehrim/__init__.py#L84>
const NEHRIM_OFFICIAL_PLUGINS: [&str; 1] = ["nehrim.esm"];

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/enderal/__init__.py#L92>
const ENDERAL_OFFICIAL_PLUGINS: [&str; 3] = [
    "enderal - forgotten stories.esm",
    "skyrim.esm",
    "update.esm",
];

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/enderalse/__init__.py#L63>
const ENDERALSE_OFFICIAL_PLUGINS: [&str; 7] = [
    "dawnguard.esm",
    "dragonborn.esm",
    "enderal - forgotten stories.esm",
    "hearthfires.esm",
    "skyrim.esm",
    "skyui_se.esp",
    "update.esm",
];

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/fallout3/__init__.py#L277>
const FO3_OFFICIAL_PLUGINS: [&str; 6] = [
    "anchorage.esm",
    "brokensteel.esm",
    "fallout3.esm",
    "pointlookout.esm",
    "thepitt.esm",
    "zeta.esm",
];

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/falloutnv/__init__.py#L103>
const FONV_OFFICIAL_PLUGINS: [&str; 11] = [
    "caravanpack.esm",
    "classicpack.esm",
    "deadmoney.esm",
    "falloutnv.esm",
    "falloutnv_lang.esp",
    "gunrunnersarsenal.esm",
    "honesthearts.esm",
    "lonesomeroad.esm",
    "mercenarypack.esm",
    "oldworldblues.esm",
    "tribalpack.esm",
];

// Taken from
// <https://github.com/loot/loot/issues/2149#issuecomment-3520601691>
const FO4_OFFICIAL_PLUGINS: [&str; 16] = [
    "dlccoast.esm",
    "dlcnukaworld.esm",
    "dlcrobot.esm",
    "dlcworkshop01.esm",
    "dlcworkshop02.esm",
    "dlcworkshop03.esm",
    "fallout4.esm",
    "ccbgsfo4044-hellfirepowerarmor.esl",
    "ccbgsfo4046-tescan.esl",
    "ccbgsfo4096-as_enclave.esl",
    "ccbgsfo4110-ws_enclave.esl",
    "ccbgsfo4115-x02.esl",
    "ccbgsfo4116-heavyflamer.esl",
    "ccfsvfo4007-halloween.esl",
    "ccotmfo4001-remnants.esl",
    "ccsbjfo4003-grenade.esl",
];

// Taken from
// <https://github.com/wrye-bash/wrye-bash/blob/ea0a4f36fc57ad904487f2dbd9ec7e8b587bb528/Mopy/bash/game/fallout4vr/__init__.py#L74>
const FO4VR_OFFICIAL_PLUGINS: [&str; 8] = [
    "dlccoast.esm",
    "dlcnukaworld.esm",
    "dlcrobot.esm",
    "dlcworkshop01.esm",
    "dlcworkshop02.esm",
    "dlcworkshop03.esm",
    "fallout4.esm",
    "fallout4_vr.esm",
];

const STARFIELD_OFFICIAL_PLUGINS: [&str; 14] = [
    "starfield.esm",
    "blueprintships-starfield.esm",
    "constellation.esm",
    "oldmars.esm",
    "shatteredspace.esm",
    "sfbgs003.esm",
    "sfbgs004.esm",
    "sfbgs006.esm",
    "sfbgs007.esm",
    "sfbgs008.esm",
    "sfbgs00d.esm",
    "sfbgs047.esm",
    "sfbgs050.esm",
    "blueprintships-sfbgs050.esm",
];

const OBLIVION_REMASTERED_OFFICIAL_PLUGINS: [&str; 15] = [
    "altardeluxe.esp",
    "altarespmain.esp",
    "altargymnavigation.esp",
    "dlcbattlehorncastle.esp",
    "dlcfrostcrag.esp",
    "dlchorsearmor.esp",
    "dlcmehrunesrazor.esp",
    "dlcorrery.esp",
    "dlcshiveringisles.esp",
    "dlcspelltomes.esp",
    "dlcthievesden.esp",
    "dlcvilelair.esp",
    "knights.esp",
    "tamrielleveledregion.esp",
    "oblivion.esm",
];

#[must_use]
pub fn is_official_plugin(game_id: GameId, plugin_name: &str) -> bool {
    let plugin_name = plugin_name.to_lowercase();

    let official_plugins: &[&str] = match game_id {
        GameId::TES3 | GameId::OpenMW => &TES3_OFFICIAL_PLUGINS,
        GameId::TES4 => &TES4_OFFICIAL_PLUGINS,
        GameId::Nehrim => &NEHRIM_OFFICIAL_PLUGINS,
        GameId::TES5 => &TES5_OFFICIAL_PLUGINS,
        GameId::Enderal => &ENDERAL_OFFICIAL_PLUGINS,
        GameId::TES5SE => &TES5SE_OFFICIAL_PLUGINS,
        GameId::EnderalSE => &ENDERALSE_OFFICIAL_PLUGINS,
        GameId::TES5VR => &TES5VR_OFFICIAL_PLUGINS,
        GameId::FO3 => &FO3_OFFICIAL_PLUGINS,
        GameId::FONV => &FONV_OFFICIAL_PLUGINS,
        GameId::FO4 => &FO4_OFFICIAL_PLUGINS,
        GameId::FO4VR => &FO4VR_OFFICIAL_PLUGINS,
        GameId::Starfield => &STARFIELD_OFFICIAL_PLUGINS,
        GameId::OblivionRemastered => &OBLIVION_REMASTERED_OFFICIAL_PLUGINS,
    };

    official_plugins.contains(&plugin_name.as_str())
}

#[cfg(test)]
mod tests {
    use array_parameterized_test::parameterized_test;

    use super::*;

    use crate::game::ALL_GAME_IDS;

    #[parameterized_test(ALL_GAME_IDS)]
    fn is_official_plugin_should_check_case_insensitively(game_id: GameId) {
        let filename = if game_id == GameId::OpenMW {
            "Tribunal.esm"
        } else {
            game_id.master_filename()
        };

        assert!(is_official_plugin(game_id, filename));
        assert!(is_official_plugin(game_id, &filename.to_lowercase()));
        assert!(is_official_plugin(game_id, &filename.to_uppercase()));
    }
}
