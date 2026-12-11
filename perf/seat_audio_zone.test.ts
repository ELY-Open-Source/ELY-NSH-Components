import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1659 SeatAudioZone: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1659" } });
  await measure(app, "1659 SeatAudioZone mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1659 SEATAUDIOZONE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
