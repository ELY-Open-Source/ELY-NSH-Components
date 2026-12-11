import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2113 RarityFrame: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2113" } });
  await measure(app, "2113 RarityFrame mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2113 RARITYFRAME");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
