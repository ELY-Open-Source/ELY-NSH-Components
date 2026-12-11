import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1810 PlaceCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1810" } });
  await measure(app, "1810 PlaceCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1810 PLACECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
