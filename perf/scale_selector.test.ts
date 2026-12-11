import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1327 ScaleSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1327" } });
  await measure(app, "1327 ScaleSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1327 SCALESELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
