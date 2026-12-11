import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2488 SchoolZone: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2488" } });
  await measure(app, "2488 SchoolZone mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2488 SCHOOLZONE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
