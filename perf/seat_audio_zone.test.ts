import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1659 SeatAudioZone: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1659" } });
  await measure(app, "1659 SeatAudioZone theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
