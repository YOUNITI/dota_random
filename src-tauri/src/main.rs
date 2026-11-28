#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::fs;
use tauri::Manager;

#[derive(Serialize, Deserialize, Clone)]
struct Item {
    name: String,
    cost: u32,
    types: Vec<String>,
    upgrades_to: Vec<String>,
    stages: Vec<String>,
    fun: bool,
    icon: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct Config {
    items: Vec<Item>,
}

#[tauri::command]
fn load_config(app: tauri::AppHandle) -> Result<Config, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let path = dir.join("builds.json");
    if !path.exists() {
        let default = default_config();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        fs::write(&path, serde_json::to_string_pretty(&default).unwrap()).map_err(|e| e.to_string())?;
        return Ok(default);
    }
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&content).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_config(app: tauri::AppHandle, config: Config) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("builds.json");
    let content = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(())
}

fn it(name: &str, cost: u32, types: &[&str], upgrades_to: &[&str], stages: &[&str], fun: bool, icon: &str) -> Item {
    Item {
        name: name.to_string(),
        cost,
        types: types.iter().map(|s| s.to_string()).collect(),
        upgrades_to: upgrades_to.iter().map(|s| s.to_string()).collect(),
        stages: stages.iter().map(|s| s.to_string()).collect(),
        fun,
        icon: icon.to_string(),
    }
}fn default_config() -> Config {
    Config {
        items: vec![
            it("Blink Dagger", 2250, &["component"], &["Arcane Blink", "Swift Blink", "Overwhelming Blink"], &[], false, "blink.png"),
            it("Blades of Attack", 450, &["component"], &["Phase Boots", "Vladmir's Offering", "Crystalys", "Armlet of Mordiggian", "Falcon Blade", "Mage Slayer"], &[], false, "blades_of_attack.png"),
            it("Broadsword", 1000, &["component"], &["Echo Sabre", "Blade Mail", "Battle Fury"], &[], false, "broadsword.png"),
            it("Chainmail", 500, &["component"], &["Phase Boots", "Witch Blade", "Mekansm", "Essence Distiller", "Solar Crest"], &[], false, "chainmail.png"),
            it("Claymore", 1350, &["component"], &["Orchid Malevolence", "Crystalys", "Shadow Blade", "Satanic"], &[], false, "claymore.png"),
            it("Helm of Iron Will", 975, &["component"], &["Crimson Guard", "Armlet of Mordiggian", "Helm of the Dominator", "Heaven's Halberd"], &[], false, "helm_of_iron_will.png"),
            it("Mithril Hammer", 1600, &["component"], &["Black King Bar", "Skull Basher", "Maelstrom", "Desolator"], &[], false, "mithril_hammer.png"),
            it("Platemail", 1400, &["component"], &["Assault Cuirass", "Shiva's Guard", "Lotus Orb"], &[], false, "platemail.png"),
            it("Quarterstaff", 900, &["component"], &["Monkey King Bar", "Butterfly", "Mask of Madness"], &[], false, "quarterstaff.png"),
            it("Quelling Blade", 100, &["component"], &["Battle Fury"], &[], false, "quelling_blade.png"),
            it("Ring of Protection", 175, &["component"], &["Buckler", "Urn of Shadows", "Soul Ring", "Pavise"], &[], false, "ring_of_protection.png"),
            it("Gauntlets of Strength", 140, &["component"], &[], &[], false, "gauntlets.png"),
            it("Slippers of Agility", 140, &["component"], &["Wraith Band", "Orb of Corrosion"], &[], false, "slippers.png"),
            it("Mantle of Intelligence", 140, &["component"], &["Bloodslinger", "Null Talisman"], &[], false, "mantle.png"),
            it("Iron Branch", 55, &["component"], &["Magic Wand"], &["starting", "early"], false, "branches.png"),
            it("Belt of Strength", 450, &["component"], &["Power Treads", "Skull Basher", "Dragon Lance", "Sange", "Drum of Endurance"], &[], false, "belt_of_strength.png"),
            it("Band of Elvenskin", 450, &["component"], &["Yasha"], &[], false, "boots_of_elves.png"),
            it("Robe of the Magi", 450, &["component"], &["Oblivion Staff", "Kaya", "Diffusal Blade", "Veil of Discord"], &[], false, "robe.png"),
            it("Circlet", 155, &["component"], &["Bracer", "Wraith Band", "Null Talisman", "Urn of Shadows"], &[], false, "circlet.png"),
            it("Ogre Axe", 1000, &["component"], &["Echo Sabre", "Aghanim's Scepter", "Black King Bar", "Eternal Shroud", "Sange", "Heaven's Halberd"], &[], false, "ogre_axe.png"),
            it("Blade of Alacrity", 1000, &["component"], &["Aghanim's Scepter", "Dragon Lance", "Yasha", "Diffusal Blade"], &[], false, "blade_of_alacrity.png"),
            it("Staff of Wizardry", 1000, &["component"], &["Eul's Scepter of Divinity", "Force Staff", "Aghanim's Scepter", "Kaya", "Rod of Atos"], &[], false, "staff_of_wizardry.png"),
            it("Ultimate Orb", 2800, &["component"], &["Linken's Sphere", "Starforge", "Eye of Skadi", "Ethereal Blade"], &[], false, "ultimate_orb.png"),
            it("Gloves of Haste", 450, &["component"], &["Power Treads", "Hand of Midas", "Maelstrom"], &[], false, "gloves.png"),
            it("Morbid Mask", 900, &["component"], &["Vladmir's Offering", "Satanic", "Mask of Madness"], &[], false, "lifesteal.png"),
            it("Ring of Regen", 175, &["component"], &["Headdress", "Tranquil Boots"], &[], false, "ring_of_regen.png"),
            it("Sage's Mask", 175, &["component"], &[], &[], false, "sobi_mask.png"),
            it("Boots of Speed", 500, &["boots"], &["Boots of Travel", "Phase Boots", "Power Treads", "Arcane Boots", "Tranquil Boots"], &[], false, "boots.png"),
            it("Gem of True Sight", 900, &["consumable"], &[], &["starting"], true, "gem.png"),
            it("Cloak", 900, &["component"], &["Eternal Shroud", "Mage Slayer"], &[], false, "cloak.png"),
            it("Talisman of Evasion", 1300, &["component"], &["Radiance", "Butterfly", "Skypiercer"], &[], false, "talisman_of_evasion.png"),
            it("Cheese", 3000, &["late"], &[], &[], false, "cheese.png"),
            it("Magic Stick", 200, &["component"], &["Magic Wand"], &[], false, "magic_stick.png"),
            it("Magic Wand", 460, &["early"], &["Holy Locket"], &[], false, "magic_wand.png"),
            it("Ghost Scepter", 1500, &["component"], &["Crella's Crozier", "Ethereal Blade"], &[], false, "ghost.png"),
            it("Clarity", 60, &["consumable"], &[], &["starting"], true, "clarity.png"),
            it("Healing Salve", 100, &["consumable"], &[], &["starting"], true, "flask.png"),
            it("Bottle", 675, &["early"], &[], &[], false, "bottle.png"),
            it("Tango", 90, &["consumable"], &[], &["starting"], true, "tango.png"),
            it("Boots of Travel", 2500, &["boots"], &["Boots of Travel 2"], &[], false, "travel_boots.png"),
            it("Phase Boots", 1450, &["boots"], &[], &[], false, "phase_boots.png"),
            it("Demon Edge", 2200, &["component"], &["Monkey King Bar", "Daedalus", "Silver Edge"], &[], false, "demon_edge.png"),
            it("Eaglesong", 2800, &["component"], &["Swift Blink", "Butterfly", "Disperser"], &[], false, "eagle.png"),
            it("Reaver", 2800, &["component"], &["Overwhelming Blink", "Heart of Tarrasque", "Satanic"], &[], false, "reaver.png"),
            it("Sacred Relic", 3400, &["component"], &["Nullifier", "Radiance"], &[], false, "relic.png"),
            it("Hyperstone", 2000, &["component"], &["Moon Shard", "Assault Cuirass", "Mjollnir"], &[], false, "hyperstone.png"),
            it("Ring of Health", 700, &["component"], &["Vanguard"], &[], false, "ring_of_health.png"),
            it("Void Stone", 700, &["component"], &["Echo Sabre", "Eul's Scepter of Divinity", "Aether Lens"], &[], false, "void_stone.png"),
            it("Mystic Staff", 2800, &["component"], &["Arcane Blink", "Wind Waker", "Parasma"], &[], false, "mystic_staff.png"),
            it("Energy Booster", 800, &["component"], &["Aether Lens", "Lotus Orb", "Aeon Disk", "Soul Booster"], &[], false, "energy_booster.png"),
            it("Point Booster", 1200, &["component"], &["Wraith Pact", "Dagon_1lvl", "Aghanim's Scepter", "Soul Booster", "Gleipnir"], &[], false, "point_booster.png"),
            it("Vitality Booster", 1000, &["component"], &["Aeon Disk", "Vanguard", "Soul Booster", "Eternal Shroud", "Consecrated Wraps", "Rod of Atos"], &[], false, "vitality_booster.png"),
            it("Power Treads", 1400, &["boots"], &[], &[], false, "power_treads.png"),
            it("Hand of Midas", 2200, &["mid"], &[], &[], false, "hand_of_midas.png"),
            it("Oblivion Staff", 1625, &["early"], &["Witch Blade", "Orchid Malevolence", "Bloodthorn"], &[], false, "oblivion_staff.png"),
            it("Perseverance", 1400, &["early"], &["Phylactery", "Linken's Sphere", "Lotus Orb", "Battle Fury", "Mage Slayer"], &[], false, "pers.png"),
            it("Bracer", 505, &["mid"], &[], &[], false, "bracer.png"),
            it("Wraith Band", 505, &["mid"], &[], &[], false, "wraith_band.png"),
            it("Null Talisman", 505, &["mid"], &[], &[], false, "null_talisman.png"),
            it("Mekansm", 1775, &["early"], &["Guardian Greaves"], &[], false, "mekansm.png"),
            it("Vladmir's Offering", 2200, &["early"], &["Ristul's Devotion", "Wraith Pact"], &[], false, "vladmir.png"),
            it("Buckler", 425, &["early"], &["Vladmir's Offering", "Assault Cuirass", "Crimson Guard"], &[], false, "buckler.png"),
            it("Ring of Basilius", 425, &["early"], &["Vladmir's Offering", "Arcane Boots"], &[], false, "ring_of_basilius.png"),
            it("Pipe of Insight", 3725, &["mid"], &[], &[], false, "pipe.png"),
            it("Urn of Shadows", 875, &["early"], &["Spirit Vessel", "Essence Distiller"], &[], false, "urn_of_shadows.png"),
            it("Headdress", 425, &["early"], &["Mekansm", "Drum of Endurance"], &[], false, "headdress.png"),
            it("Scythe of Vyse", 5200, &["mid"], &[], &[], false, "sheepstick.png"),
            it("Orchid Malevolence", 3275, &["early"], &["Bloodthorn"], &[], false, "orchid.png"),
            it("Eul's Scepter of Divinity", 2600, &["early"], &["Wind Waker"], &[], false, "cyclone.png"),
            it("Force Staff", 2200, &["early"], &["Caduceus", "Hurricane Pike"], &[], false, "force_staff.png"),
            it("Dagon_5lvl", 7400, &["mid"], &[], &[], false, "dagon.png"),
            it("Dagon_4lvl", 6300, &["early"], &["Dagon_5lvl"], &[], false, "dagon.png"),
            it("Dagon_3lvl", 5200, &["early"], &["Dagon_4lvl"], &[], false, "dagon.png"),
            it("Dagon_2lvl", 4100, &["early"], &["Dagon_3lvl"], &[], false, "dagon.png"),
            it("Dagon_1lvl", 3000, &["early"], &["Dagon_2lvl"], &[], false, "dagon.png"),
            it("Aghanim's Scepter", 4200, &["early"], &[], &[], false, "ultimate_scepter.png"),
            it("Refresher Orb", 5000, &["mid"], &[], &[], false, "refresher.png"),
            it("Assault Cuirass", 5125, &["mid"], &[], &[], false, "assault.png"),
            it("Heart of Tarrasque", 5200, &["mid"], &[], &[], false, "heart.png"),
            it("Black King Bar", 4050, &["mid"], &[], &[], false, "black_king_bar.png"),

            it("Shiva's Guard", 4500, &["mid"], &[], &[], false, "shivas_guard.png"),
            it("Bloodstone", 4700, &["mid"], &[], &[], false, "bloodstone.png"),
            it("Linken's Sphere", 4800, &["mid"], &[], &[], false, "sphere.png"),
            it("Vanguard", 1700, &["early"], &["Crimson Guard"], &[], false, "vanguard.png"),
            it("Blade Mail", 2350, &["mid"], &[], &[], false, "blade_mail.png"),
            it("Soul Booster", 3000, &["early"], &["Angel's Demise", "Bloodstone", "Crella's Crozier", "Octarine Core"], &[], false, "soul_booster.png"),
            it("Divine Rapier", 5600, &["mid"], &[], &[], false, "rapier.png"),
            it("Monkey King Bar", 5000, &["mid"], &[], &[], false, "monkey_king_bar.png"),
            it("Radiance", 4700, &["mid"], &[], &[], false, "radiance.png"),
            it("Butterfly", 5000, &["mid"], &[], &[], false, "butterfly.png"),
            it("Daedalus", 5100, &["mid"], &[], &[], false, "greater_crit.png"),
            it("Skull Basher", 2875, &["early"], &["Abyssal Blade"], &[], false, "basher.png"),
            it("Battle Fury", 3900, &["mid"], &[], &[], false, "bfury.png"),
            it("Manta Style", 4550, &["mid"], &[], &[], false, "manta.png"),
            it("Crystalys", 2000, &["early"], &["Daedalus"], &[], false, "lesser_crit.png"),
            it("Armlet of Mordiggian", 2500, &["early"], &[], &[], false, "armlet.png"),
            it("Shadow Blade", 3250, &["early"], &["Silver Edge"], &[], false, "invis_sword.png"),
            it("Sange and Yasha", 4000, &["mid"], &[], &[], false, "sange_and_yasha.png"),
            it("Satanic", 5050, &["mid"], &[], &[], false, "satanic.png"),
            it("Mjollnir", 5500, &["mid"], &[], &[], false, "mjollnir.png"),
            it("Eye of Skadi", 5900, &["mid"], &[], &[], false, "skadi.png"),
            it("Sange", 2000, &["early"], &["Sange and Yasha", "Kaya and Sange", "Skypiercer"], &[], false, "sange.png"),
            it("Helm of the Dominator", 2550, &["mid"], &[], &[], false, "helm_of_the_dominator.png"),
            it("Maelstrom", 2950, &["early"], &["Mjollnir"], &[], false, "maelstrom.png"),
            it("Desolator", 3500, &["mid"], &[], &[], false, "desolator.png"),
            it("Yasha", 2000, &["early"], &["Manta Style", "Sange and Yasha", "Yasha and Kaya"], &[], false, "yasha.png"),
            it("Mask of Madness", 1800, &["mid"], &[], &[], false, "mask_of_madness.png"),
            it("Diffusal Blade", 2500, &["early"], &["Disperser"], &[], false, "diffusal_blade.png"),
            it("Ethereal Blade", 5200, &["mid"], &[], &[], false, "ethereal_blade.png"),
            it("Soul Ring", 805, &["mid"], &[], &[], false, "soul_ring.png"),
            it("Arcane Boots", 1500, &["boots"], &["Guardian Greaves"], &[], false, "arcane_boots.png"),
            it("Orb of Venom", 350, &["component"], &["Mage Slayer", "Hydra's Breath"], &[], false, "orb_of_venom.png"),
            it("Drum of Endurance", 1625, &["early"], &["Boots of Bearing"], &[], false, "ancient_janggo.png"),
            it("Veil of Discord", 1700, &["early"], &["Bloodstone"], &[], false, "veil_of_discord.png"),
            it("Rod of Atos", 2250, &["early"], &["Gleipnir"], &[], false, "rod_of_atos.png"),
            it("Abyssal Blade", 6150, &["mid"], &[], &[], false, "abyssal_blade.png"),
            it("Heaven's Halberd", 2400, &["early"], &["Skypiercer"], &[], false, "heavens_halberd.png"),
            it("Tranquil Boots", 900, &["boots"], &["Boots of Bearing"], &[], false, "tranquil_boots.png"),
            it("Shadow Amulet", 900, &["component"], &["Shadow Blade", "Glimmer Cape"], &[], false, "shadow_amulet.png"),
            it("Enchanted Mango", 65, &["consumable"], &[], &["starting"], true, "enchanted_mango.png"),
            it("Boots of Travel 2", 4500, &["boots", "upgraded_boots"], &[], &[], false, "travel_boots_2.png"),
            it("Meteor Hammer", 2750, &["early"], &["Starforge"], &[], false, "meteor_hammer.png"),
            it("Nullifier", 4350, &["mid"], &[], &[], false, "nullifier.png"),
            it("Lotus Orb", 3850, &["mid"], &[], &[], false, "lotus_orb.png"),
            it("Solar Crest", 2575, &["mid"], &[], &[], false, "solar_crest.png"),
            it("Guardian Greaves", 4350, &["boots", "upgraded_boots"], &[], &[], false, "guardian_greaves.png"),
            it("Aether Lens", 2100, &["early"], &[], &[], false, "aether_lens.png"),
            it("Octarine Core", 4900, &["mid"], &[], &[], false, "octarine_core.png"),
            it("Dragon Lance", 1900, &["early"], &["Hurricane Pike", "Abyssal Blade", "Harpoon", "Hydra's Breath"], &[], false, "dragon_lance.png"),
            it("Faerie Fire", 65, &["consumable"], &[], &["starting"], false, "faerie_fire.png"),
            it("Blight Stone", 300, &["component"], &["Desolator", "Orb of Corrosion"], &[], false, "blight_stone.png"),
            it("Crimson Guard", 3725, &["mid"], &[], &[], false, "crimson_guard.png"),
            it("Wind Lace", 225, &["component"], &["Eul's Scepter of Divinity", "Drum of Endurance", "Solar Crest", "Tranquil Boots"], &[], false, "wind_lace.png"),
            it("Moon Shard", 4000, &["mid"], &[], &[], false, "moon_shard.png"),
            it("Silver Edge", 5700, &["mid"], &[], &[], false, "silver_edge.png"),
            it("Bloodthorn", 6250, &["mid"], &[], &[], false, "bloodthorn.png"),
            it("Echo Sabre", 2700, &["early"], &["Harpoon"], &[], false, "echo_sabre.png"),
            it("Glimmer Cape", 2150, &["mid"], &[], &[], false, "glimmer_cape.png"),
            it("Aeon Disk", 3000, &["mid"], &[], &[], false, "aeon_disk.png"),
            it("Kaya", 2000, &["early"], &["Meteor Hammer", "Kaya and Sange", "Yasha and Kaya"], &[], false, "kaya.png"),
            it("Crown", 450, &["component"], &["Holy Locket", "Dagon_1lvl", "Meteor Hammer", "Consecrated Wraps", "Helm of the Dominator"], &[], false, "crown.png"),
            it("Hurricane Pike", 4450, &["mid"], &[], &[], false, "hurricane_pike.png"),
            it("Infused Raindrops", 225, &["consumable"], &[], &["starting"], true, "infused_raindrop.png"),
            it("Spirit Vessel", 2725, &["mid"], &[], &[], false, "spirit_vessel.png"),
            it("Holy Locket", 2250, &["mid"], &[], &[], false, "holy_locket.png"),
            it("Aghanim's Blessing", 5800, &["mid"], &[], &[], false, "ultimate_scepter_2.png"),
            it("Kaya and Sange", 4000, &["mid"], &[], &[], false, "kaya_and_sange.png"),
            it("Yasha and Kaya", 4000, &["mid"], &[], &[], false, "yasha_and_kaya.png"),
            it("Ring of Tarrasque", 1700, &["component"], &["Heart of Tarrasque", "Boots of Bearing"], &[], false, "ring_of_tarrasque.png"),
            it("Voodoo Mask", 650, &["component"], &["Ristul's Devotion", "Veil of Discord"], &[], false, "voodoo_mask.png"),
            it("Blitz Knuckles", 1000, &["component"], &["Oblivion Staff", "Monkey King Bar", "Shadow Blade"], &[], false, "blitz_knuckles.png"),
            it("Witch Blade", 2775, &["early"], &["Parasma"], &[], false, "witch_blade.png"),
            it("Orb of Corrosion", 880, &["mid"], &[], &[], false, "orb_of_corrosion.png"),
            it("Falcon Blade", 1125, &["mid"], &[], &[], false, "falcon_blade.png"),
            it("Mage Slayer", 3100, &["mid"], &[], &[], false, "mage_slayer.png"),
            it("Overwhelming Blink", 6800, &["mid"], &[], &[], false, "overwhelming_blink.png"),
            it("Swift Blink", 6800, &["mid"], &[], &[], false, "swift_blink.png"),
            it("Arcane Blink", 6800, &["mid"], &[], &[], false, "arcane_blink.png"),
            it("Aghanim's Shard", 1400, &["mid"], &[], &[], false, "aghanims_shard.png"),
            it("Wind Waker", 6800, &["mid"], &[], &[], false, "wind_waker.png"),
            it("Boots of Bearing", 4225, &["boots", "upgraded_boots"], &[], &[], false, "boots_of_bearing.png"),
            it("Harpoon", 4700, &["mid"], &[], &[], false, "harpoon.png"),
            it("Disperser", 6100, &["mid"], &[], &[], false, "disperser.png"),
            it("Phylactery", 2600, &["early"], &["Angel's Demise", "Caduceus"], &[], false, "phylactery.png"),
            it("Diadem", 1000, &["component"], &["Phylactery", "Spirit Vessel", "Manta Style"], &[], false, "diadem.png"),
            it("Blood Grenade", 50, &["consumable"], &["Bloodslinger"], &["starting"], true, "blood_grenade.png"),
            it("Pavise", 1250, &["early"], &["Solar Crest"], &[], false, "pavise.png"),
            it("Gleipnir", 4650, &["mid"], &[], &[], false, "gungir.png"),
            it("Orb of Frost", 300, &["component"], &["Eye of Skadi", "Orb of Corrosion"], &[], false, "orb_of_frost.png"),
            it("Parasma", 5975, &["mid"], &[], &[], false, "parasma.png"),
            it("Khanda", 5600, &["mid"], &[], &[], false, "khanda.png"),
            it("Splintmail", 950, &["component"], &["Ristul's Devotion", "Shiva's Guard", "Nullifier", "Blade Mail"], &[], false, "splintmail.png"),
            it("Shawl", 450, &["component"], &["Consecrated Wraps", "Glimmer Cape"], &[], false, "shawl.png"),
            it("Wizard Hat", 250, &["component"], &["Dagon_1lvl", "Essence Distiller", "Arcane Boots", "Pavise"], &[], false, "wizard_hat.png"),
            it("Essence Distiller", 1775, &["mid"], &[], &[], false, "essence_distiller.png"),
            it("Consecrated Wraps", 2600, &["mid"], &[], &[], false, "consecrated_wraps.png"),
            it("Crella's Crozier", 4800, &["mid"], &[], &[], false, "crellas_crozier.png"),
            it("Hydra's Breath", 5900, &["mid"], &[], &[], false, "hydras_breath.png"),
            it("Chasm Stone", 900, &["component"], &["Shiva's Guard", "Gleipnir"], &[], false, "chasm_stone.png"),
            it("Bloodslinger", 925, &["mid"], &[], &[], false, "bloodslinger.png"),
            it("Ristul's Devotion", 3800, &["mid"], &[], &[], false, "ristuls_devotion.png"),
            it("Starforge", 6000, &["mid"], &[], &[], false, "starforge.png"),
            it("Skypiercer", 6000, &["mid"], &[], &[], false, "skypiercer.png"),
            it("Sabatons of Mordiggian", 5950, &["mid"], &[], &[], false, "berserkers_sabatons.png"),
            it("Caduceus", 5400, &["mid"], &[], &[], false, "caduceus.png"),
        ],
    }
}
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![load_config, save_config])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
