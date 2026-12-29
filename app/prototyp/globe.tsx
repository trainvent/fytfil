"use client";

const gameUrl = "/spiel/index.html";
const mapUrl = "/weltkarte";
const title = "Fytfil – 3D-Globus";

export default function Globe() {
  return (
    <iframe
      className="gameFrame"
      title={title}
      src={gameUrl}
      onLoad={({ currentTarget }) => {
        if (!currentTarget.contentDocument?.getElementById("game")) {
          window.location.replace(mapUrl);
        }
      }}
    />
  );
}
