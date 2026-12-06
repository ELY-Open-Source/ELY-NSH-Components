import { mount, signal, Storage, Text, View } from "nsh";
import { Carousel, ImageCropper, Playlist } from "ely-nsh";
import knob from "../assets/knob.png";
import fader from "../assets/fader.png";
import pads from "../assets/pads.png";

// Test-only probes: each controlled media part writes what it reports as `<name>=<json>`; storage `only` picks the case.
const only = await Storage.getItem("only");
const slides = [{ src: knob, caption: "One" }, { src: fader, caption: "Two" }, { src: pads, caption: "Three" }];
const many = Array.from({ length: 10 }, (_, i) => slides[i % 3]);
const tracks = [{ title: "A", value: "1:00" }, { title: "B", value: "2:00" }, { title: "C", value: "3:00" }];
const long = Array.from({ length: 400 }, (_, i) => ({ title: `Track ${i + 1}`, value: "1:00" }));

function Fixture() {
  const slide = signal(0), track = signal<number | null>(null), crop = signal<any>(null);
  return (
    <View class="w-full max-w-[480px] h-[600px] gap-2 p-6">
      {only === "Carousel" && <Carousel label="Probe" slides={slides} index={slide()} onChange={({ value }) => slide.set(value)} />}
      {only === "Carousel10" && <Carousel label="Probe" slides={many} index={slide()} onChange={({ value }) => slide.set(value)} />}
      {only === "Playlist" && <Playlist label="Probe" items={tracks} rowCount={3} current={track()} onPress={({ value }) => track.set(value)} />}
      {only === "Playlist400" && <Playlist label="Probe" items={long} rowCount={400} current={track()} onPress={({ value }) => track.set(value)} />}
      {only === "ImageCropper" && <ImageCropper label="Probe" src={knob} onChange={({ value }) => crop.set(value)} />}
      <Text>{`slide=${slide()}`}</Text>
      <Text>{`track=${JSON.stringify(track())}`}</Text>
      <Text>{`crop=${crop() ? [crop().x, crop().y, crop().width, crop().height].map((n: number) => Math.round(n * 100)).join(",") : "none"}`}</Text>
    </View>
  );
}

mount(Fixture);
