declare module './admin1.json' {
  const data: {
    source: string;
    provinces: Array<{
      id: string;
      name: string;
      iso2: string;
      rings: number[][][];
    }>;
  };
  export default data;
}
