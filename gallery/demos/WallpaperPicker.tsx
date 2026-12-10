import { View } from "nsh";
import { WallpaperPicker } from "ely/car";
import { sample } from "../samples/car";

/** 1670 WallpaperPicker: the screen's wallpaper: a plate for each, the one in use framed, and which screens it goes on. */
export function Demo() {
  return (
    <View class="gap-6">
      <WallpaperPicker images={sample.wallpapers} names={sample.wallpaper_names} current={0} target={0} />
      <WallpaperPicker images={sample.wallpapers} names={sample.wallpaper_names} current={2} target={2} variant="film" />
    </View>
  );
}
