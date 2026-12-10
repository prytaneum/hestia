import { connect } from '../../../packages/ui/src/frame/index';

connect().then(() => Reflect.set(self, '__joined', true));
