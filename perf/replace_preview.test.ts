import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1260 ReplacePreview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1260" } });
  await measure(app, "1260 ReplacePreview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1260 REPLACEPREVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
