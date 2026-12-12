import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2454 ShelterLocations: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2454" } });
  await measure(app, "2454 ShelterLocations theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
