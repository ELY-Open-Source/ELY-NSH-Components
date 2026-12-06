import { mount, Picker, signal, Storage, Text, View } from "nsh";
import { Button, CameraCapture, ImageCompare, MediaControls, PlaybackSpeed, Scrubber, SubtitleTrack, VolumeControl } from "ely-nsh";
import knob from "../assets/knob.png";
import fader from "../assets/fader.png";

// Test-only probes: each controlled media control writes what it reports as `<name>=<value>`; storage `only` picks the case.
const only = await Storage.getItem("only");

function Fixture() {
  const compare = signal("none"), level = signal(0.7), rate = signal(1), track = signal(""), at = signal(60);
  const top = signal(1), volume = signal(0.5);
  const playing = signal(false), full = signal(false), photo = signal<string | null>(null), camera = signal("none");
  const take = async () => {
    const [picked] = await Picker.pickImages();
    camera.set("capture");
    if (picked) photo.set(URL.createObjectURL(picked.file));
  };
  return (
    <View class="w-[480px] h-[700px] gap-2 p-6">
      {only === "ImageCompare" && <ImageCompare label="Probe" before={knob} after={fader} beforeLabel="Old" afterLabel="New" onChange={({ value }) => compare.set(String(value))} />}
      {only === "VolumeControl" && <VolumeControl label="Probe" value={level()} max={1} onChange={({ value }) => level.set(value)} />}
      {only === "VolumeMax" && <VolumeControl label="Probe" value={level()} max={top()} onChange={({ value }) => level.set(value)} />}
      {only === "VolumeMax" && <Button label="Shrink" onPress={() => top.set(0.5)} />}
      {only === "PlaybackSpeed" && <PlaybackSpeed label="Probe" value={rate()} onChange={({ value }) => rate.set(value)} />}
      {only === "SubtitleTrack" && <SubtitleTrack label="Probe" tracks={["English", "Spanish"]} value={track()} onChange={({ value }) => track.set(value)} />}
      {only === "SubtitleBlank" && <SubtitleTrack label="Probe" tracks={["Off", "", "English"]} value={track()} onChange={({ value }) => track.set(value)} />}
      {only === "Scrubber" && <Scrubber label="Probe" value={at()} max={120} onChange={({ value }) => at.set(value)} />}
      {only === "MediaControls" && <MediaControls label="Probe" playing={playing()} position={at()} length={120} volume={volume()} expanded={full()} onVolume={({ value }) => volume.set(value)}
        onPlaying={({ value }) => playing.set(value)} onSeek={({ value }) => at.set(value)} onExpand={({ value }) => full.set(value)} />}
      {only === "CameraCapture" && <CameraCapture label="Probe" photo={photo()} onCapture={take} onSwitch={() => camera.set("switch")}
        onRetake={() => { photo.set(null); camera.set("retake"); }} onUse={() => camera.set("use")} />}
      <Text>{`volume=${volume()}`}</Text>
      <Text>{`compare=${compare()}`}</Text>
      <Text>{`level=${level()}`}</Text>
      <Text>{`rate=${rate()}`}</Text>
      <Text>{`track=${track() || "off"}`}</Text>
      <Text>{`at=${at()}`}</Text>
      <Text>{`playing=${playing()} full=${full()}`}</Text>
      <Text>{`camera=${camera()}`}</Text>
    </View>
  );
}

mount(Fixture);
