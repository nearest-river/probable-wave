
use probable_wave::prelude::*;


fn main()-> anyhow::Result<()> {
  init();

  let initial_state=QuantumState::new(4,3,1,SpinProjection::Up)?;
  let atom=HydrogenAtom::new(initial_state);

  let mut scene=Scene::new();

  scene.with_atom(atom);

  Engine::new()
  .with_scene(scene)
  .with_background_color(Rgb::from_u32(0x080808))
  .with_title("probable wave")
  .run();

  Ok(())
}


#[cfg(not(target_arch="wasm32"))]
fn init() {
  env_logger::builder()
  .filter_level(log::LevelFilter::Info)
  .init();
}

#[cfg(target_arch="wasm32")]
fn init() {
  use wasm_bindgen::UnwrapThrowExt;

  console_log::init_with_level(log::Level::Debug)
  .unwrap_throw();
}





