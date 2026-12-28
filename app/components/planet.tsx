import Image from "next/image";
import styles from "../poster.module.css";

const cities = {
  berlin: [469, 281],
  madrid: [269, 413],
  lagos: [356, 815],
  nairobi: [698, 839],
  mumbai: [996, 574],
  cairo: [617, 546],
  moscow: [658, 258],
  capeTown: [558, 1150],
};

const flights = [
  "M469 281 Q318 123 269 413",
  "M469 281 Q551 128 658 258",
  "M469 281 C224 250 167 648 356 815",
  "M469 281 Q641 323 617 546",
  "M617 546 Q846 313 996 574",
  "M356 815 Q530 618 698 839",
  "M356 815 Q291 1052 558 1150",
  "M698 839 Q515 671 617 546",
  "M996 574 Q1060 824 698 839",
  "M658 258 Q954 118 996 574",
  "M269 413 Q-80 190 -118 670",
  "M996 574 Q1243 215 1346 539",
  "M698 839 Q1135 1124 1333 674",
];

export default function Planet() {
  return (
    <div className={styles.planet} aria-hidden="true">
      <Image
        src="/earth.webp"
        alt=""
        width={1254}
        height={1254}
        unoptimized
        priority
      />
      <svg viewBox="0 0 1254 1254" fill="none">
        {flights.map((d, i) => (
          <g key={d} className={styles.route}>
            <path d={d} />
            <path
              d={d}
              pathLength="100"
              className={styles.signal}
              style={{ animationDelay: `-${i * 0.73}s` }}
            />
          </g>
        ))}
        {Object.values(cities).map(([x, y], i) => (
          <g key={x} transform={`translate(${x} ${y})`} className={styles.node}>
            <circle
              r="16"
              className={styles.wave}
              style={{ animationDelay: `-${i * 0.43}s` }}
            />
            <circle r="14" />
            <circle r="7" />
          </g>
        ))}
      </svg>
    </div>
  );
}
