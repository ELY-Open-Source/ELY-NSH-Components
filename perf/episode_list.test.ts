import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1989 EpisodeList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1989" } });
  await measure(app, "1989 EpisodeList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1989 EPISODELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
