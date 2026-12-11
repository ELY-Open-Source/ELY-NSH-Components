import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2507 PublicCameraRequest: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2507" } });
  await measure(app, "2507 PublicCameraRequest mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2507 PUBLICCAMERAREQUEST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
