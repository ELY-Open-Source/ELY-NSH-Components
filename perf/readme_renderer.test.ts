import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1177 ReadmeRenderer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1177" } });
  await measure(app, "1177 ReadmeRenderer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1177 READMERENDERER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
