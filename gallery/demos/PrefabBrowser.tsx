import { View } from "nsh";
import { PrefabBrowser } from "ely/game";
import { sample } from "../samples/game";

/** 2172 PrefabBrowser: the prefabs on disk: the folder's path, its folders and prefabs as a list or grid, and a search to narrow them. */
export function Demo() {
  return (
    <View class="gap-6">
      <PrefabBrowser path={sample.prefab_path} folders={sample.prefab_folders} rows={sample.prefabs} />
      <PrefabBrowser path={sample.prefab_path} folders={sample.prefab_folders} rows={sample.prefabs} variant="grid" />
    </View>
  );
}
