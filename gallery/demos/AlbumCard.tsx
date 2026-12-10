import { View } from "nsh";
import { AlbumCard } from "ely/audio";
import { sample } from "../samples/audio";

/** 1372 AlbumCard: an album as a card: the cover, the title, the artist, the year and track count, and a key to play it. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlbumCard cover={sample.cover} title="Tidal" artist="Mira Vos" year={2024} tracks={11} />
      <AlbumCard cover={sample.cover} title="North Roads" artist="Halden" year={2021} tracks={9} variant="ink" />
    </View>
  );
}
