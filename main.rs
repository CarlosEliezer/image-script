use std::fs::File;
use std::io::BufReader;
use rodio::{ Decoder, OutputStreamBuilder, Sink };

fn main() {
   let stream_handle = OutputStreamBuilder::open_default_stream()
         .expect("open default audio stream");
   let file = BufReader::new(File::open("song.mp3").unwrap());
   let sink = Sink::connect_new(&stream_handle.mixer());
   let source = Decoder::new(file).unwrap();

   sink.append(source);
   sink.sleep_until_end();
}