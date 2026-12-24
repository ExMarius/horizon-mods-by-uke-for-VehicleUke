fn car_light(light: u32, game: &Game<'_>, entity: &EntityRenderState, block: [i32; 3]) -> u32 {
    let catalog = super::general::general_type_catalog();
    if !game
        .resident_entities
        .general
        .rows
        .iter()
        .any(|row| row.id == entity.id && catalog.key(row.type_slot) == "vehicleuke:car")
    {
        return light;
    }
    // General entities normally sample the block at their feet. The car's body extends
    // above that block; sample above the chassis/roof too so nearby terrain cannot make
    // the whole model look buried. Keep the brightest channel at each height, including
    // nearby block light, and preserve actual darkness when all samples are dark.
    let mut sky = light & 0xF0;
    let mut block_light = (light >> 8) & 0xF0;
    for height in [1, 2] {
        let sample = game.world.light(block[0], block[1] + height, block[2]);
        sky = sky.max(u32::from(sample >> 4) * 16);
        block_light = block_light.max(u32::from(sample & 15) * 16);
    }
    sky | (block_light << 8)
}
