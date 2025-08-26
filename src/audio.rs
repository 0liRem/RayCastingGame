// audio.rs - Sistema de audio mejorado y más robusto

use rodio::{OutputStream, OutputStreamHandle, Sink, Source};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;

pub struct AudioSystem {
    _stream: OutputStream, // Mantener el stream vivo
    stream_handle: OutputStreamHandle,
    sinks: HashMap<String, Sink>,
    volume: f32,
}

impl AudioSystem {
    pub fn new() -> Result<Self, String> {
        let (stream, stream_handle) = OutputStream::try_default()
            .map_err(|e| format!("Error creando stream de audio: {}", e))?;
        
        Ok(AudioSystem {
            _stream: stream, // Prefijo con _ para evitar warning de variable no usada
            stream_handle,
            sinks: HashMap::new(),
            volume: 1.0,
        })
    }

    pub fn load_sound(&mut self, name: &str, file_path: &str) -> Result<(), String> {
        // Verificar que el archivo existe
        if !Path::new(file_path).exists() {
            println!("Archivo de audio no encontrado: {}", file_path);
            return Ok(()); // No es crítico, continúa sin el sonido
        }

        // Crear un nuevo sink para este sonido
        let sink = Sink::try_new(&self.stream_handle)
            .map_err(|e| format!("Error creando sink para {}: {}", name, e))?;
        
        sink.set_volume(self.volume);
        sink.pause(); // Pausado por defecto
        
        self.sinks.insert(name.to_string(), sink);
        Ok(())
    }

    fn create_source(file_path: &str) -> Result<rodio::Decoder<BufReader<File>>, String> {
        let file = File::open(Path::new(file_path))
            .map_err(|e| format!("Error abriendo archivo {}: {}", file_path, e))?;
        
        rodio::Decoder::new(BufReader::new(file))
            .map_err(|e| format!("Error decodificando audio {}: {}", file_path, e))
    }

    pub fn play(&mut self, name: &str, file_path: &str, looped: bool) {
        // Verificar que el sink existe
        if !self.sinks.contains_key(name) {
            if let Err(e) = self.load_sound(name, file_path) {
                println!("Error cargando sonido {}: {}", name, e);
                return;
            }
        }

        if let Some(sink) = self.sinks.get_mut(name) {
            // Detener cualquier sonido actual en este sink
            sink.stop();
            
            // Crear nuevo sink para evitar problemas de reutilización
            if let Ok(new_sink) = Sink::try_new(&self.stream_handle) {
                new_sink.set_volume(self.volume);
                
                // Cargar y reproducir la fuente
                match Self::create_source(file_path) {
                    Ok(source) => {
                        if looped {
                            new_sink.append(source.repeat_infinite());
                        } else {
                            new_sink.append(source);
                        }
                        new_sink.play();
                        
                        // Reemplazar el sink anterior
                        self.sinks.insert(name.to_string(), new_sink);
                    },
                    Err(e) => {
                        println!("❌ Error creando fuente de audio para {}: {}", name, e);
                    }
                }
            }
        }
    }

    pub fn stop(&mut self, name: &str) {
        if let Some(sink) = self.sinks.get_mut(name) {
            sink.stop();
        }
    }

    pub fn pause(&mut self, name: &str) {
        if let Some(sink) = self.sinks.get_mut(name) {
            sink.pause();
        }
    }

    pub fn resume(&mut self, name: &str) {
        if let Some(sink) = self.sinks.get_mut(name) {
            sink.play();
        }
    }

    pub fn set_volume(&mut self, volume: f32) {
        let volume = volume.clamp(0.0, 1.0);
        self.volume = volume;
        
        // Actualizar volumen de todos los sinks existentes
        for sink in self.sinks.values_mut() {
            sink.set_volume(volume);
        }
    }

    pub fn get_volume(&self) -> f32 {
        self.volume
    }

    pub fn is_playing(&self, name: &str) -> bool {
        if let Some(sink) = self.sinks.get(name) {
            !sink.empty()
        } else {
            false
        }
    }

    // Limpiar sinks que ya no están reproduciendo
    pub fn cleanup_finished(&mut self) {
        self.sinks.retain(|name, sink| {
            let keep = !sink.empty();
            keep
        });
    }
}