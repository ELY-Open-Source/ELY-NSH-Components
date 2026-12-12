import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1610 DeviceSharing: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1610" } });
  await measure(app, "1610 DeviceSharing theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
