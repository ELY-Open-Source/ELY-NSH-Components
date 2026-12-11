import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1539 CameraFeed: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1539" } });
  await measure(app, "1539 CameraFeed mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1539 CAMERAFEED");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
