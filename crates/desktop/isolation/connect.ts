import { connect } from '../../../packages/ui/src/frame';

connect().then(() => Reflect.set(self, '__joined', true));
