import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2571 EmbeddingStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2571" } });
  await measure(app, "2571 EmbeddingStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2571 EMBEDDINGSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
