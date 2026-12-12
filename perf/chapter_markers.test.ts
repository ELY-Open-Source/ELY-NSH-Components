import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1981 ChapterMarkers: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1981" } });
  await measure(app, "1981 ChapterMarkers theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
