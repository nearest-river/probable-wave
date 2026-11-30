
use wgpu::*;
use std::borrow::Cow;



#[derive(Debug)]
pub struct PipelineBuilder<'a> {
  cull_mode: Option<Face>,
  shader_source: Option<&'a str>,
  vertex_entry: Option<&'a str>,
  fragment_entry: Option<&'a str>,
  px_fmt: TextureFormat,
  depth_stencil: Option<DepthStencilState>,
  bind_group_layouts: Vec<Option<&'a BindGroupLayout>>,
  vertex_buffer_layouts: Vec<Option<VertexBufferLayout<'a>>>,
}



impl<'a> PipelineBuilder<'a> {
  #[inline(always)]
  pub const fn new()-> Self {
    Self {
      vertex_entry: None,
      depth_stencil: None,
      shader_source: None,
      fragment_entry: None,
      cull_mode: Some(Face::Back),
      bind_group_layouts: Vec::new(),
      px_fmt: TextureFormat::Rgba8Unorm,
      vertex_buffer_layouts: Vec::new(),
    }
  }

  #[inline(always)]
  pub const fn new_with_shader(shader_source: &'a str,vertex_entry: &'a str,fragment_entry: &'a str)-> Self {
    let mut this=Self::new();

    this.with_shader(shader_source, vertex_entry, fragment_entry);
    this
  }

  #[inline(always)]
  pub fn add_vertex_buffer_layout(&mut self,layout: VertexBufferLayout<'a>)-> &mut Self {
    self.vertex_buffer_layouts.push(Some(layout));
    self
  }

  #[allow(unused)]
  #[inline(always)]
  pub fn add_vertex_buffer_layouts(&mut self,vertex_buffer_layouts: &[VertexBufferLayout<'a>])-> &mut Self {
    self.vertex_buffer_layouts.reserve(vertex_buffer_layouts.len());
    for layout in vertex_buffer_layouts {
      self.vertex_buffer_layouts.push(Some(layout.clone()));
    }

    self
  }

  #[inline(always)]
  pub fn add_bind_group_layout(&mut self,layout: &'a BindGroupLayout)-> &mut Self {
    self.bind_group_layouts.push(Some(layout));
    self
  }

  #[allow(unused)]
  #[inline(always)]
  pub fn add_bind_group_layouts(&mut self,bind_group_layouts: &'a [BindGroupLayout])-> &mut Self {
    self.vertex_buffer_layouts.reserve(bind_group_layouts.len());
    for layout in bind_group_layouts {
      self.bind_group_layouts.push(Some(layout));
    }

    self
  }

  #[inline(always)]
  pub const fn with_shader(&mut self,shader_source: &'a str,vertex_entry: &'a str,fragment_entry: &'a str)-> &mut Self {
    self.shader_source=Some(shader_source);
    self.vertex_entry=Some(vertex_entry);
    self.fragment_entry=Some(fragment_entry);

    self
  }

  #[inline(always)]
  pub const fn with_pixel_format(&mut self,px_fmt: TextureFormat)-> &mut Self {
    self.px_fmt=px_fmt;
    self
  }

  #[inline(always)]
  pub const fn with_depth_stencil(&mut self,depth_stencil: DepthStencilState)-> &mut Self {
    self.depth_stencil=Some(depth_stencil);
    self
  }

  #[inline(always)]
  pub const fn with_cull_mode(&mut self,cull_mode: Face)-> &mut Self {
    self.cull_mode=Some(cull_mode);
    self
  }

  #[inline(always)]
  pub const fn with_no_cull(&mut self)-> &mut Self {
    self.cull_mode=None;
    self
  }

  pub fn build(&self,dev: &Device)-> RenderPipeline {
    let shader_source=self.shader_source.expect("no shader source provided");

    let shader_module_desc=ShaderModuleDescriptor {
      label: Some("shader module"),
      source: ShaderSource::Wgsl(Cow::Borrowed(shader_source)),
    };
    let shader_module=dev.create_shader_module(shader_module_desc);

    let pipeline_layout_desc=PipelineLayoutDescriptor {
      label: Some("render pipeline layout"),
      bind_group_layouts: self.bind_group_layouts.as_slice(),
      ..Default::default()
    };
    let pipeline_layout=dev.create_pipeline_layout(&pipeline_layout_desc);

    let render_targets=[Some(ColorTargetState {
      format: self.px_fmt,
      write_mask: ColorWrites::ALL,
      blend: Some(BlendState::REPLACE),
    })];

    let render_pipeline_desc=RenderPipelineDescriptor {
      cache: None,
      multiview_mask: None,
      depth_stencil: self.depth_stencil.clone(),
      label: Some("render pipeline"),
      layout: Some(&pipeline_layout),
      multisample: MultisampleState {
        mask: !0,
        count: 1,
        alpha_to_coverage_enabled: false,
      },
      vertex: VertexState {
        module: &shader_module,
        entry_point: self.vertex_entry,
        buffers: &self.vertex_buffer_layouts,
        compilation_options: PipelineCompilationOptions::default(),
      },
      fragment: Some(FragmentState {
        module: &shader_module,
        targets: &render_targets,
        entry_point: self.fragment_entry,
        compilation_options: PipelineCompilationOptions::default(),
      }),
      primitive: PrimitiveState {
        topology: PrimitiveTopology::TriangleList,
        strip_index_format: None,
        front_face: FrontFace::Ccw,
        cull_mode: self.cull_mode,
        polygon_mode: PolygonMode::Fill,
        unclipped_depth: false,
        conservative: false,
      },
    };

    dev.create_render_pipeline(&render_pipeline_desc)
  }
}


impl Default for PipelineBuilder<'_> {
  #[inline(always)]
  fn default()-> Self {
    Self::new()
  }
}




























