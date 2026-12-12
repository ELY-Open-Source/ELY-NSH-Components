import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2527 ChatTranscript: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2527" } });
  await measure(app, "2527 ChatTranscript theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
