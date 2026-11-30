
use glam::prelude::*;

use std::{
  mem,
  rc::Rc,
  sync::Arc,
  cell::RefCell,
};

use crate::{
  model::*,
  prelude::*,
  renderer::Renderer,
};

use winit::{
  dpi::PhysicalSize,
  application::ApplicationHandler,
  window::{
    Window,
    WindowId,
  },
  event_loop::{
    EventLoop,
    EventLoopProxy,
    ActiveEventLoop,
  },
  event::{
    DeviceId,
    DeviceEvent,
    MouseButton,
    WindowEvent,
    ElementState,
    MouseScrollDelta,
  },
};

pub struct Engine {
  state: State,
  event_loop: EventLoop<()>,
}

impl Engine {
  #[inline]
  pub fn new()-> Self {
    let event_loop=EventLoop::<()>::with_user_event().build().unwrap();
    let mut state=State::default();
    state.proxy=Some(event_loop.create_proxy());

    Self { state,event_loop }
  }

  #[inline(always)]
  pub fn with_title(mut self,title: impl Into<String>)-> Self {
    self.state.title=title.into();
    self
  }

  #[inline(always)]
  pub fn with_clear_color(mut self,color: impl IntoColor)-> Self {
    self.state.clear_color=color.into_color();
    self
  }

  #[inline(always)]
  pub fn with_inner_size(mut self,inner_size: PhysicalSize<u32>)-> Self {
    self.state.inner_size=Some(inner_size);
    self
  }

  #[inline(always)]
  pub fn with_scene(mut self,scene: Scene)-> Self {
    self.state.scene=scene;
    self
  }

  #[inline(always)]
  pub fn with_background_color(mut self,color: impl IntoColor)-> Self {
    self.state.background_color=color.into_color();
    self
  }

  #[inline]
  pub fn run(self) {
    let Self { state, event_loop }=self;

    #[cfg(target_arch="wasm32")]
    {
      use winit::platform::web::EventLoopExtWebSys;
      event_loop.spawn_app(state);
    }

    #[cfg(not(target_arch="wasm32"))]
    {
      let mut state=state;
      event_loop.run_app(&mut state).unwrap();
    }
  }
}

#[cfg_attr(not(target_arch="wasm32"),allow(unused))]
struct State {
  title: String,
  clear_color: Color,
  background_color: Color,
  inner_size: Option<PhysicalSize<u32>>,

  renderer: Option<Renderer>,
  window: Option<Arc<Window>>,

  #[cfg(target_arch="wasm32")]
  resize_listener: Option<wasm_bindgen::closure::Closure<dyn FnMut()>>,

  egui_ctx: egui::Context,
  egui_state: Option<egui_winit::State>,
  egui_renderer: Option<egui_wgpu::Renderer>,

  scene: Scene,
  dragging: bool,
  clip: Vec3A,
  n: u32,
  l: u32,
  m: i32,

  proxy: Option<EventLoopProxy<()>>,
  renderer_slot: Rc<RefCell<Option<Renderer>>>,
}

impl State {
  fn initialize_renderer(&mut self,renderer: Renderer) {
    let window=self.window
    .as_ref()
    .expect("window must exist before renderer initialization");

    let egui_state=egui_winit::State::new(
      self.egui_ctx.clone(),
      egui::ViewportId::ROOT,
      window,
      Some(window.scale_factor() as f32),
      None,
      None,
    );

    let egui_renderer=egui_wgpu::Renderer::new(
      &renderer.dev,
      renderer.surface_format(),
      egui_wgpu::RendererOptions::PREDICTABLE,
    );

    self.egui_state=Some(egui_state);
    self.egui_renderer=Some(egui_renderer);
    self.renderer=Some(renderer);

    window.request_redraw();
  }

  fn control_panel(&mut self)-> bool {
    use egui::*;

    let mut changed=false;
    egui::Window::new("hydrogen atom")
    .default_pos([20.0,20.0])
    .default_width(260.0)
    .resizable(false)
    .show(&self.egui_ctx,|ui| {
      ui.heading("quantum state");
      ui.add_space(8.0);

      changed|=ui
      .add(Slider::new(&mut self.n,1..=7).text("n · principal"))
      .changed();

      self.l=self.l.min(self.n-1);
      changed|=ui
      .add(Slider::new(&mut self.l,0..=self.n - 1).text("l · azimuthal"))
      .changed();

      self.m=self.m.clamp(-(self.l as i32),self.l as i32);
      changed|=ui
      .add(
        Slider::new(&mut self.m,-(self.l as i32)..=(self.l as i32))
        .text("m · magnetic"),
      )
      .changed();

      ui.add_space(12.0);
      ui.separator();
    });

    changed
  }
}

impl ApplicationHandler<()> for State {
  fn resumed(&mut self,event_loop: &ActiveEventLoop) {
    if self.window.is_some() {
      return;
    }

    let mut attributes=Window::default_attributes()
    .with_title(mem::take(&mut self.title));

    #[cfg(not(target_arch="wasm32"))]
    {
      let size=self.inner_size.or_else(|| {
        event_loop.primary_monitor().map(|monitor| {
          let size = monitor.size();

          PhysicalSize::new(
            size.width * 4 / 5,
            size.height * 4 / 5,
          )
        })
      });

      if let Some(size)=size {
        attributes=attributes.with_inner_size(size);
      }
    }

    #[cfg(target_arch="wasm32")]
    {
      use winit::dpi::LogicalSize;
      use winit::platform::web::WindowAttributesExtWebSys;

      let browser=web_sys::window()
      .expect("browser window unavailable");

      if let Some(size)=self.inner_size {
        attributes=attributes.with_inner_size(size);
      } else {
        let width=browser.inner_width().unwrap().as_f64().unwrap();
        let height=browser.inner_height().unwrap().as_f64().unwrap();

        attributes=attributes.with_inner_size(LogicalSize::new(width, height));
      }

      attributes = attributes.with_append(true);
    }

    let window=Arc::new(
      event_loop.create_window(attributes)
      .expect("failed to create window")
    );

    self.window=Some(window.clone());

    #[cfg(target_arch = "wasm32")]
    if self.inner_size.is_none() {
      use winit::dpi::LogicalSize;
      use wasm_bindgen::{
        JsCast,
        closure::Closure,
      };

      let browser=web_sys::window().unwrap();
      let browser_for_callback=browser.clone();
      let app_window=window.clone();

      let resize=Closure::<dyn FnMut()>::new(move || {
        let width=browser_for_callback
        .inner_width()
        .unwrap()
        .as_f64()
        .unwrap();

        let height=browser_for_callback
        .inner_height()
        .unwrap()
        .as_f64()
        .unwrap();

        let _=app_window.request_inner_size(LogicalSize::new(width, height));
      });

      browser
      .add_event_listener_with_callback("resize",resize.as_ref().unchecked_ref())
      .unwrap();

      self.resize_listener=Some(resize);
    }


    #[cfg(target_arch="wasm32")]
    {
      let proxy=self.proxy
      .as_ref()
      .expect("event-loop proxy must be initialized")
      .clone();
      let renderer_slot=self.renderer_slot.clone();
      let clear_color=self.clear_color;
      let background_color=self.background_color;

      wasm_bindgen_futures::spawn_local(async move {
        let renderer=Renderer::new(window,clear_color,background_color).await;
        *renderer_slot.borrow_mut()=Some(renderer);
        let _=proxy.send_event(());
      });
    }

    #[cfg(not(target_arch="wasm32"))]
    {
      let renderer=pollster::block_on(Renderer::new(window,self.clear_color,self.background_color));
      self.initialize_renderer(renderer);
    }
  }

  fn user_event(&mut self,_event_loop: &ActiveEventLoop,_event: ()) {
    #[cfg(target_arch="wasm32")]
    {
      // Drop the RefMut before borrowing the whole State mutably.
      let renderer={ self.renderer_slot.borrow_mut().take() };
      if let Some(renderer)=renderer {
        self.initialize_renderer(renderer);
      }
    }
  }

  fn window_event(&mut self,event_loop: &ActiveEventLoop,window_id: WindowId,event: WindowEvent) {
    let Some(window)=self.window.clone() else {
      return;
    };

    if window.id()!=window_id {
      return;
    }

    if let Some(egui_state)=&mut self.egui_state {
      let response=egui_state.on_window_event(&window,&event);
      if response.consumed {
        self.dragging=false;
      }
    }

    match event {
      WindowEvent::CloseRequested=> event_loop.exit(),
      WindowEvent::Resized(size)=> {
        if let Some(renderer)=&mut self.renderer {
          renderer.resize(size);
        }
      },
      WindowEvent::RedrawRequested=> {
        let Some(egui_state)=&mut self.egui_state else {
          return;
        };

        let logical_width=window.inner_size().width as f32 / window.scale_factor() as f32;
        let zoom=(logical_width / 1280.0).sqrt().clamp(0.55, 1.0);
        self.egui_ctx.set_zoom_factor(zoom);


        let raw_input=egui_state.take_egui_input(&window);
        let ctx=self.egui_ctx.clone();
        let mut quantum_state_changed=false;

        let output=ctx.run_ui(raw_input,|_| {
          quantum_state_changed=self.control_panel();
        });

        let egui::FullOutput { platform_output, mut textures_delta, shapes, pixels_per_point, .. }=output;

        self.egui_state
        .as_mut()
        .unwrap()
        .handle_platform_output(&window,platform_output);

        let paint_jobs=ctx.tessellate(shapes,pixels_per_point);

        if quantum_state_changed {
          let Some(renderer)=&self.renderer else {
            return;
          };

          self.scene.set_quantum_state(
            QuantumState::new(self.n,self.l,self.m,SpinProjection::Up).unwrap(),
            renderer,
          );
        }

        let (Some(renderer),Some(egui_renderer))=(&mut self.renderer,&mut self.egui_renderer) else {
          return;
        };

        self.scene.render(
          renderer,
          self.clip,
          pixels_per_point,
          egui_renderer,
          &paint_jobs,
          &textures_delta,
        );

        textures_delta.clear();
      },
      WindowEvent::MouseInput { state, button: MouseButton::Left, .. }=> {
        self.dragging=state==ElementState::Pressed;
      },
      WindowEvent::MouseWheel { delta, .. }=> {
        let amount=match delta {
          MouseScrollDelta::LineDelta(_,y)=> y,
          MouseScrollDelta::PixelDelta(position)=> position.y as f32 / 120.0,
        };

        if let Some(renderer)=&mut self.renderer {
          renderer.zoom_camera(amount);
        }
      },
      WindowEvent::Focused(false)=> {
        self.dragging=false;
      },
      _=> {},
    }
  }

  fn device_event(&mut self,_event_loop: &ActiveEventLoop,_device_id: DeviceId,event: DeviceEvent) {
    if !self.dragging {
      return;
    }

    let DeviceEvent::MouseMotion { delta }=event else {
      return;
    };

    if let Some(renderer)=&mut self.renderer {
      renderer.orbit_camera(delta.0 as f32,-delta.1 as f32);
    }
  }

  fn about_to_wait(&mut self,_event_loop: &ActiveEventLoop) {
    if let Some(window)=&self.window {
      window.request_redraw();
    }
  }
}

impl Default for State {
  #[inline(always)]
  fn default()-> Self {
    Self {
      window: None,
      renderer: None,
      dragging: false,
      inner_size: None,
      scene: Scene::new(),
      title: "brush window".to_owned(),
      clear_color: Color::default(),
      background_color: Color::default(),
      #[cfg(target_arch="wasm32")]
      resize_listener: None,
      egui_ctx: egui::Context::default(),
      egui_state: None,
      egui_renderer: None,
      clip: Vec3A::ONE,
      n: 4,
      l: 3,
      m: 1,
      proxy: None,
      renderer_slot: Rc::new(RefCell::new(None)),
    }
  }
}









