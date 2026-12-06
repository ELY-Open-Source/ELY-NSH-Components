import { View, Picker, cleanup, signal } from "nsh";
import { CameraCapture } from "ely-nsh";

export default function CameraCaptureDemo() {
  const photo = signal<string | null>(null);
  // Each photo's object URL is released when another replaces it or the demo goes.
  const show = (url: string | null) => {
    const old = photo();
    if (old) URL.revokeObjectURL(old);
    photo.set(url);
  };
  cleanup(() => show(null));
  const take = async () => {
    const [picked] = await Picker.pickImages({ maxDimension: 2048 });
    if (picked) show(URL.createObjectURL(picked.file));
  };
  return (
    <View class="w-full max-w-[480px] gap-9">
      <CameraCapture label="Studio camera" photo={photo()} onCapture={take} onRetake={() => show(null)}
        onUse={() => console.log("camera use", photo())} onSwitch={() => console.log("camera switch")} />
    </View>
  );
}
