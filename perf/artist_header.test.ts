import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1373 ArtistHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1373" } });
  await measure(app, "1373 ArtistHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1373 ARTISTHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
