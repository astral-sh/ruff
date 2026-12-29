type X[T: ] = int
type X[T1: , T2] = int
type X[*Ts:, T] = T
type X[**P:] = int
