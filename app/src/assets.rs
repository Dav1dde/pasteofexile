use shared::{AscendancyOrClass, GameVersion};

pub fn ascendancy_image(version: GameVersion, value: AscendancyOrClass) -> &'static str {
    use shared::{
        Ascendancy::*,
        AscendancyOrClass::*,
        Class::*,
        GameVersion::{One, Two},
    };

    macro_rules! icon {
        ($version:literal, $file:ident) => {
            concat!(
                "https://assets.pobb.in/",
                $version,
                "/Art/2DArt/UIImages/Common/Icon",
                stringify!($file),
                ".webp"
            )
        };
    }

    match (version, value) {
        // PoE 2
        (Two, Class(Ranger)) => icon!(2, DexFour),
        (Two, Ascendancy(Deadeye)) => icon!(2, DexFour_Ranger1),
        (Two, Ascendancy(Pathfinder)) => icon!(2, DexFour_Ranger3),
        (_, Class(Huntress)) => icon!(2, DexFourb),
        (_, Ascendancy(Amazon)) => icon!(2, DexFourb_Huntress1),
        (_, Ascendancy(SpiritWalker)) => icon!(2, DexFourb_Huntress2),
        (_, Ascendancy(Ritualist)) => icon!(2, DexFourb_Huntress3),
        (_, Class(Warrior)) => icon!(2, StrFourb),
        (_, Ascendancy(Titan)) => icon!(2, StrFourb_Warrior1),
        (_, Ascendancy(Warbringer)) => icon!(2, StrFourb_Warrior2),
        (_, Ascendancy(SmithOfKitava)) => icon!(2, StrFourb_Warrior3),
        (Two, Class(Duelist)) => icon!(2, StrDexFour),
        (_, Ascendancy(MasterAtArms)) => icon!(2, StrDexFour_Duelist1),
        (_, Ascendancy(Knight)) => icon!(2, StrDexFour_Duelist2),
        (_, Class(Mercenary)) => icon!(2, StrDexFourb),
        (_, Ascendancy(Tactician)) => icon!(2, StrDexFourb_Mercenary1),
        (_, Ascendancy(WitchHunter)) => icon!(2, StrDexFourb_Mercenary2),
        (_, Ascendancy(GemlingLegionnaire)) => icon!(2, StrDexFourb_Mercenary3),
        (_, Class(Druid)) => icon!(2, StrIntFourb),
        (_, Ascendancy(Oracle)) => icon!(2, StrIntFourb_Druid1),
        (_, Ascendancy(Shaman)) => icon!(2, StrIntFourb_Druid2),
        (Two, Class(Witch)) => icon!(2, IntFour),
        (_, Ascendancy(Infernalist)) => icon!(2, IntFour_Witch1),
        (_, Ascendancy(BloodMage)) => icon!(2, IntFour_Witch2),
        (_, Ascendancy(Lich)) => icon!(2, IntFour_Witch3),
        (_, Ascendancy(AbyssalLich)) => icon!(2, IntFour_Witch3b),
        (_, Class(Sorceress)) => icon!(2, IntFourb),
        (_, Ascendancy(Stormweaver)) => icon!(2, IntFourb_Sorceress1),
        (_, Ascendancy(Chronomancer)) => icon!(2, IntFourb_Sorceress2),
        (_, Ascendancy(DiscipleOfVarashta)) => icon!(2, IntFourb_Sorceress3),
        (Two, Class(Shadow)) => icon!(2, DexIntFour),
        (Two, Ascendancy(Assassin)) => icon!(2, DexIntFour_Shadow1),
        (_, Ascendancy(Infiltrator)) => icon!(2, DexIntFour_Shadow2),
        (_, Class(Monk)) => icon!(2, DexIntFourb),
        (_, Ascendancy(MartialArtist)) => icon!(2, DexIntFourb_Monk1),
        (_, Ascendancy(Invoker)) => icon!(2, DexIntFourb_Monk2),
        (_, Ascendancy(AcolyteOfChayula)) => icon!(2, DexIntFourb_Monk3),

        // PoE 1
        (One, Class(Duelist)) => icon!(1, StrDex),
        (_, Class(Marauder)) => icon!(1, Str),
        (One, Class(Ranger)) => icon!(1, Dex),
        (_, Class(Scion)) => icon!(1, StrDexInt),
        (One, Class(Shadow)) => icon!(1, DexInt),
        (_, Class(Templar)) => icon!(1, StrInt),
        (One, Class(Witch)) => icon!(1, Int),
        (_, Ascendancy(Ascendant)) => icon!(1, StrDexInt_Ascendant),
        (One, Ascendancy(Assassin)) => icon!(1, DexInt_Assassin),
        (_, Ascendancy(Berserker)) => icon!(1, Str_Berserker),
        (_, Ascendancy(Champion)) => icon!(1, StrDex_Champion),
        (_, Ascendancy(Chieftain)) => icon!(1, Str_Chieftain),
        (One, Ascendancy(Deadeye)) => icon!(1, Dex_Deadeye),
        (_, Ascendancy(Elementalist)) => icon!(1, Int_Elementalist),
        (_, Ascendancy(Gladiator)) => icon!(1, StrDex_Gladiator),
        (_, Ascendancy(Guardian)) => icon!(1, StrInt_Guardian),
        (_, Ascendancy(Hierophant)) => icon!(1, StrInt_Hierophant),
        (_, Ascendancy(Inquisitor)) => icon!(1, StrInt_Inquisitor),
        (_, Ascendancy(Juggernaut)) => icon!(1, Str_Juggernaut),
        (_, Ascendancy(Necromancer)) => icon!(1, Int_Necromancer),
        (_, Ascendancy(Occultist)) => icon!(1, Int_Occultist),
        (One, Ascendancy(Pathfinder)) => icon!(1, Dex_Pathfinder),
        (_, Ascendancy(Raider)) => icon!(1, Dex_Raider),
        (_, Ascendancy(Reliquarian)) => icon!(1, StrDexInt_Reliquarian),
        (_, Ascendancy(Luminary)) => icon!(1, StrDexInt_Luminary),
        // No new asset for Warden yet.
        (_, Ascendancy(Warden)) => icon!(1, Dex_Raider),
        (_, Ascendancy(Saboteur)) => icon!(1, DexInt_Saboteur),
        (_, Ascendancy(Slayer)) => icon!(1, StrDex_Slayer),
        (_, Ascendancy(Trickster)) => icon!(1, DexInt_Trickster),

        (_, Ascendancy(asc)) => ascendancy_image(version, Class(asc.class())),
    }
}

pub fn logo() -> &'static str {
    "/apple-touch-icon.png"
}

pub fn item_image_url(v: GameVersion, item_image_name: &str) -> String {
    let name =
        percent_encoding::utf8_percent_encode(item_image_name, percent_encoding::NON_ALPHANUMERIC);
    match v {
        GameVersion::One => format!("https://assets.pobb.in/1/{name}.webp"),
        GameVersion::Two => format!("https://assets.pobb.in/2/{name}.webp"),
    }
}

#[cfg(test)]
mod tests {
    use shared::{Ascendancy, Class, GameVersion};

    use crate::assets::ascendancy_image;

    #[test]
    fn test_ascendancy_images() {
        assert_eq!(
            "https://assets.pobb.in/1/Art/2DArt/UIImages/Common/IconStrDexInt_Ascendant.webp",
            ascendancy_image(GameVersion::One, Ascendancy::Ascendant.into())
        );
        assert_eq!(
            "https://assets.pobb.in/1/Art/2DArt/UIImages/Common/IconStrInt_Hierophant.webp",
            ascendancy_image(GameVersion::One, Ascendancy::Hierophant.into())
        );
        assert_eq!(
            "https://assets.pobb.in/1/Art/2DArt/UIImages/Common/IconDexInt.webp",
            ascendancy_image(GameVersion::One, Class::Shadow.into())
        );
    }
}
