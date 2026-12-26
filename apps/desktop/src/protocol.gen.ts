// `pnpm protocol`이 만든 파일이다. 손으로 고치지 않는다.

export const PROTOCOL = 1;

export type HelloParams = { 
/**
 * 부른 쪽의 통신 번호.
 */
protocol?: number, };

export type HelloResult = { 
/**
 * 데몬의 통신 번호.
 */
protocol: number, 
/**
 * 데몬의 버전.
 */
version: string, };

export type Verbs = {
  "hello": { params: HelloParams; result: HelloResult };
};
