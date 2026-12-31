//! O quadro na placa de vídeo: uma textura por `video`, e um triângulo que a desenha.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use glacier_media::Quadro;
use iced::widget::shader::{Pipeline, Primitive, Viewport};
use iced::{Rectangle, wgpu};

/// Uma textura que ninguém desenha por este tempo é de um vídeo que saiu da tela. As janelas
/// dividem as texturas, então um quadro sem ela não basta para jogá-la fora.
const VALIDADE: Duration = Duration::from_secs(3);

#[derive(Default)]
pub(super) struct Imagem {
    pub nome: String,
    /// O da sessão.
    pub id: u64,
    pub quadro: Arc<Quadro>,
    /// O teto de linhas do quadro.
    pub teto: u32,
}

impl std::fmt::Debug for Imagem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Imagem({} {})", self.nome, self.quadro.numero)
    }
}

pub(super) struct Placa {
    pipeline: wgpu::RenderPipeline,
    filtro: wgpu::Sampler,
    formato: wgpu::TextureFormat,
    texturas: HashMap<u64, Textura>,
}

struct Textura {
    textura: wgpu::Texture,
    grupo: wgpu::BindGroup,
    enviado: u64,
    usada: Instant,
}

impl Pipeline for Placa {
    fn new(placa: &wgpu::Device, _: &wgpu::Queue, alvo: wgpu::TextureFormat) -> Self {
        let modulo = placa.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("glacier video"),
            source: wgpu::ShaderSource::Wgsl(include_str!("video.wgsl").into()),
        });
        let pipeline = placa.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("glacier video"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &modulo,
                entry_point: Some("vertice"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &modulo,
                entry_point: Some("cor"),
                compilation_options: Default::default(),
                targets: &[Some(alvo.into())],
            }),
            multiview: None,
            cache: None,
        });
        let filtro = placa.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // A textura acompanha o alvo: misturar os dois lava as cores.
        let formato = if alvo.is_srgb() {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };
        Self {
            pipeline,
            filtro,
            formato,
            texturas: HashMap::new(),
        }
    }

    fn trim(&mut self) {
        self.texturas.retain(|_, t| t.usada.elapsed() < VALIDADE);
    }
}

impl Placa {
    fn textura(&self, placa: &wgpu::Device, tamanho: wgpu::Extent3d) -> Textura {
        let textura = placa.create_texture(&wgpu::TextureDescriptor {
            label: Some("glacier video"),
            size: tamanho,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.formato,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let vista = textura.create_view(&Default::default());
        let grupo = placa.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glacier video"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&vista),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.filtro),
                },
            ],
        });
        Textura {
            textura,
            grupo,
            enviado: 0,
            usada: Instant::now(),
        }
    }
}

impl Primitive for Imagem {
    type Pipeline = Placa;

    fn prepare(
        &self,
        p: &mut Placa,
        placa: &wgpu::Device,
        fila: &wgpu::Queue,
        area: &Rectangle,
        janela: &Viewport,
    ) {
        let escala = janela.scale_factor();
        super::servico::olhar(
            &self.nome,
            (area.width * escala).round() as u32,
            (area.height * escala).round() as u32,
            self.teto,
            area.height,
        );
        let q = &self.quadro;
        if q.numero == 0 {
            return;
        }
        let tamanho = wgpu::Extent3d {
            width: q.tamanho.largura,
            height: q.tamanho.altura,
            depth_or_array_layers: 1,
        };
        if p.texturas
            .get(&self.id)
            .is_none_or(|t| t.textura.size() != tamanho)
        {
            let nova = p.textura(placa, tamanho);
            p.texturas.insert(self.id, nova);
        }
        let Some(t) = p.texturas.get_mut(&self.id) else {
            return;
        };
        t.usada = Instant::now();
        if t.enviado == q.numero {
            super::ritmo::repetiu(&self.nome);
            return;
        }
        super::ritmo::mostrou(&self.nome, q, t.enviado);
        t.enviado = q.numero;
        super::quadros::soltar_posicao(&self.nome);
        fila.write_texture(
            t.textura.as_image_copy(),
            &q.pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(q.passo as u32),
                rows_per_image: None,
            },
            tamanho,
        );
    }

    fn draw(&self, p: &Placa, passe: &mut wgpu::RenderPass<'_>) -> bool {
        if self.quadro.numero != 0
            && let Some(t) = p.texturas.get(&self.id)
        {
            passe.set_pipeline(&p.pipeline);
            passe.set_bind_group(0, &t.grupo, &[]);
            passe.draw(0..3, 0..1);
        }
        true
    }
}
