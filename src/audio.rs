use rodio::{Decoder, OutputStream, Sink, Source};
use std::fs::File;
use std::io::BufReader;

pub struct AudioSystem {
    _stream: OutputStream,
    stream_handle: rodio::OutputStreamHandle,
    music_sink: Sink,

    // Timer global para todos los efectos de sonido
    sound_timer: f32,
    // Tiempo de espera: duración del sonido (~2s) + pausa (2s) = 4s
    sound_wait_time: f32,
}

impl AudioSystem {
    pub fn new() -> Self {
        println!("Initializing audio system with rodio...");

        // Inicializar stream de audio
        let (_stream, stream_handle) = OutputStream::try_default()
            .expect("Failed to initialize audio output");

        // Crear sink para música (loop continuo)
        let music_sink = Sink::try_new(&stream_handle).unwrap();

        // Cargar música ambiente
        if let Ok(file) = File::open("assets/music/vhs_white_noise.mp3") {
            let source = Decoder::new(BufReader::new(file)).unwrap();
            music_sink.append(source.repeat_infinite());
            music_sink.set_volume(0.3);
            music_sink.pause(); // Iniciar pausado
            println!("✓ Loaded: vhs_white_noise.mp3");
        } else {
            println!("✗ Could not load vhs_white_noise.mp3");
        }

        // Verificar que existan los sonidos
        for i in 1..=5 {
            let path = format!("assets/sounds/scan{}.mp3", i);
            if File::open(&path).is_ok() {
                println!("✓ Found: scan{}.mp3", i);
            } else {
                println!("✗ Missing: {}", path);
            }
        }

        if File::open("assets/sounds/found.mp3").is_ok() {
            println!("✓ Found: found.mp3");
        } else {
            println!("✗ Missing: found.mp3");
        }

        AudioSystem {
            _stream,
            stream_handle,
            music_sink,
            sound_timer: 0.0,
            sound_wait_time: 4.0, // 2s de sonido + 2s de pausa
        }
    }

    pub fn start_music(&mut self) {
        self.music_sink.play();
        println!("🎵 Playing ambient music (looping)...");
    }

    pub fn update(&mut self, delta: f32, distance_to_entity: f32, time: f32) {
        self.sound_timer += delta;

        let is_very_close = distance_to_entity < 2.5;
        let is_close = distance_to_entity < 8.0;

        // Solo reproducir si ha pasado suficiente tiempo desde el último sonido
        // Esto garantiza: duración del sonido + 2s de pausa entre sonidos
        if self.sound_timer >= self.sound_wait_time {
            if is_very_close {
                // Muy cerca: reproducir "found" (dura ~4s)
                self.play_found();
                self.sound_timer = -2.0; // -2s extra porque found dura el doble
            } else if is_close {
                // Cerca: reproducir scan aleatorio (dura ~2s)
                self.play_random_scan(distance_to_entity, time);
                self.sound_timer = 0.0; // Resetear timer global
            }
        }
    }

    fn play_found(&self) {
        if let Ok(file) = File::open("assets/sounds/found.mp3") {
            if let Ok(source) = Decoder::new(BufReader::new(file)) {
                let _ = self.stream_handle.play_raw(source.convert_samples().amplify(0.7));
                println!("🔊 FOUND!");
            }
        }
    }

    fn play_random_scan(&self, distance: f32, time: f32) {
        // Elegir scan aleatorio (1-5)
        let index = ((time * 7.0) as usize % 5) + 1;

        // Calcular volumen basado en distancia (más cerca = más fuerte)
        let volume = ((8.0 - distance) / 8.0).clamp(0.1, 0.6);

        let path = format!("assets/sounds/scan{}.mp3", index);
        if let Ok(file) = File::open(&path) {
            if let Ok(source) = Decoder::new(BufReader::new(file)) {
                let _ = self.stream_handle.play_raw(source.convert_samples().amplify(volume));
                println!("🔊 SCAN {} (vol: {:.1})", index, volume);
            }
        }
    }

    pub fn stop_music(&mut self) {
        self.music_sink.pause();
        println!("🔇 Music stopped");
    }
}
