import { View } from "nsh";
import { LevelEditorCanvas } from "ely/game";
import { sample } from "../samples/game";

/** 2166 LevelEditorCanvas: laying out a level: the board to draw on with select, brush, line, box, ellipse, label and eraser, the layers to draw on, and the grid's snap. */
export function Demo() {
  return (
    <View class="gap-6">
      <LevelEditorCanvas layers={sample.layers} layer={0} snap={1} />
      <LevelEditorCanvas layers={sample.layers} layer={2} snap={0} variant="ruled" />
    </View>
  );
}
