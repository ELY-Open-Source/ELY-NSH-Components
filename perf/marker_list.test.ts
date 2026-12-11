import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1398 MarkerList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1398" } });
  await measure(app, "1398 MarkerList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1398 MARKERLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
