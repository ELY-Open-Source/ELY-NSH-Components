import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1284 ZoomControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1284" } });
  await measure(app, "1284 ZoomControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1284 ZOOMCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
