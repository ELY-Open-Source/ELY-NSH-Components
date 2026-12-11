import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1427 ClipMetadata: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1427" } });
  await measure(app, "1427 ClipMetadata mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1427 CLIPMETADATA");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
