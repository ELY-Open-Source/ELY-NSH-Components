import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0277 ShareSheet: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0277" } });
  await measure(app, "0277 ShareSheet mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0277 SHARESHEET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
