import { View } from "nsh";
import { ArtistHeader } from "ely/audio";
import { sample } from "../samples/audio";

/** 1373 ArtistHeader: the top of an artist's page: the photo, the name in large type, monthly listeners, and keys to play and follow. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArtistHeader name="Halden" photo={sample.cover} listeners={48210} />
      <ArtistHeader name="Mira Vos" photo={sample.cover} listeners={1203400} pressed variant="square" />
    </View>
  );
}
