import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1477 RenderProgress: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1477" } });
  await measure(app, "1477 RenderProgress mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1477 RENDERPROGRESS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
