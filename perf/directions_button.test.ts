import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1814 DirectionsButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1814" } });
  await measure(app, "1814 DirectionsButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1814 DIRECTIONSBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
