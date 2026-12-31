// The written half of the design: forces, energy, particles, weather and events. now: true means it runs on this page or on the live island today; false means designed, not built.
export const FORCES = [
  ['Gravity', 'Pulls everything down. Water finds the valley, slopes slide, molten metal sinks out of the slag, dropped rocks kill.', true],
  ['Heat', 'Flows from hot to cold through everything. Most changes to matter come from it.', true],
  ['Light', 'The sun warms, dries and grows. Later it also casts shade and can be gathered by clear, curved things.', true],
  ['Flowing water', 'Carries soil, seeds and heat, and floods low ground. Later it pushes wheels and boats.', true],
  ['Wind', 'Brings the rain and drives fire. Later it pushes anything wide and light.', true],
  ['Push, grip and friction', 'Things rest on, rub against and shove each other. Later, rubbing also makes heat and wears both sides down.', true],
  ['Spring', 'A bent thing wants to go back. Bending stores effort and letting go returns it at once.', true],
  ['Breaking', 'Every thing gives way at the weakest spot. How it breaks depends on what it is made of and its shape.', true],
  ['Pressure', 'Water and air push back. Light things float, steam shut in wants out.', false],
  ['Sound', 'Struck, hollow or tight things ring, and calls carry with distance. Their language needs this one.', false],
  ['Magnets and sparks', 'Left for later. Their places in the design are kept free.', false],
];
export const ENERGY = [['Sunlight', 'comes in every day'], ['Plants', 'store a little of it'], ['Food and fuel', 'hold it until eaten or burned'], ['Muscle and fire', 'spend it on moving, lifting, bending, heating'], ['Lost warmth', 'where all of it ends up']];
export const PARTICLES = [
  ['Sand and soil', 'Pile up to a steep slope, then slide. Water moves them.', false], ['Water drops', 'Run downhill, soak in, freeze, rise as mist.', false], ['Snow and ice', 'Settle in the cold, melt into spring floods, split wet stone.', true], ['Ash', 'Falls downwind of fire. Feeds the soil, and its salt washes out.', true],
  ['Smoke', 'Rises, drifts and gathers under roofs. Dries meat, chokes sleepers, can be seen from far off.', false], ['Steam', 'Lifts, pushes and turns back into drops on cold things.', false], ['Sparks', 'Ride the wind and light what is dry.', false], ['Seeds and spores', 'Travel by wind, water and people. Grow, or start a rot.', false], ['Dust and salt spray', 'Dust smothers and stains. Spray salts the shore and speeds up rust.', false],
];
export const EVENTS = [
  ['Flood', 'Long rain on soaked or bare ground', 'The river rises for days', 'Rich mud, moved soil', true], ['Drought', 'The sea stays cool and the clouds stay away', 'Leaves brown, pools shrink', 'Dead wood, thin plants', true], ['Wildfire', 'Lightning or a careless fire on dry growth', 'Smoke on the wind', 'Ash that feeds the next growth', true], ['Landslide', 'Steep, soaked soil without roots', 'Trees lean, small falls', 'A scar, and new stone laid open', true], ['Storm', 'A strong swing of the weather', 'The wind turns, birds go quiet', 'Broken trees, driftwood', true], ['Hard frost', 'A cold, wet winter', 'Clear, still evenings', 'Cracked stone, less food', true],
  ['Earthquake', 'Strain that builds underground', 'Small shakes', 'Fallen slopes', true], ['Eruption', 'Heat that builds under the peak', 'Warm ground, smoke', 'New land, black glass, ash', true], ['Sickness', 'Foul food and water, crowding', 'A few weak people', 'Fear of a place or a food', false], ['Plenty', 'A wet, warm year after a fire', 'Flowers everywhere', 'More children, more animals', false], ['Falling star', 'Chance. The only event with no cause on the island', 'A light in the sky', 'A crater with bare grey metal', false],
];
