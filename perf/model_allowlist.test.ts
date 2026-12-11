import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2632 ModelAllowlist: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2632" } });
  await measure(app, "2632 ModelAllowlist mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2632 MODELALLOWLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
