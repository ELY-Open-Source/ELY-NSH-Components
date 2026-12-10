import { View } from "nsh";
import { PresetBrowser } from "ely/audio";
import { sample } from "../samples/audio";

/** 1318 PresetBrowser: the sounds saved for an instrument: a search, chips to filter by category, the presets with their categories, and a key to load the one chosen. */
export function Demo() {
  return (
    <View class="gap-6">
      <PresetBrowser presets={sample.patch_names} kinds={sample.patch_kinds} categories={sample.patch_categories} />
      <PresetBrowser presets={sample.patch_names} kinds={sample.patch_kinds} categories={sample.patch_categories} variant="index" />
    </View>
  );
}
