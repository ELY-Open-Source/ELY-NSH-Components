import { View } from "nsh";
import { MapScreen } from "ely/game";
import { sample } from "../samples/game";

/** 2125 MapScreen: the world map: the map itself, the layers to show such as quests, traders and fast travel, the places to travel to, and a key to travel there. */
export function Demo() {
  return (
    <View class="gap-6">
      <MapScreen map={sample.art} region={sample.areas[0]} places={sample.travel_points} distances={sample.travel_distances} />
      <MapScreen map={sample.art} region={sample.areas[1]} places={sample.travel_points} distances={sample.travel_distances} variant="frame" />
    </View>
  );
}
