# generated from rosidl_generator_py/resource/_idl.py.em
# with input from vision_interfaces:msg/AutoAim.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import math  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_AutoAim(type):
    """Metaclass of message 'AutoAim'."""

    _CREATE_ROS_MESSAGE = None
    _CONVERT_FROM_PY = None
    _CONVERT_TO_PY = None
    _DESTROY_ROS_MESSAGE = None
    _TYPE_SUPPORT = None

    __constants = {
    }

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('vision_interfaces')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'vision_interfaces.msg.AutoAim')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__msg__auto_aim
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__msg__auto_aim
            cls._CONVERT_TO_PY = module.convert_to_py_msg__msg__auto_aim
            cls._TYPE_SUPPORT = module.type_support_msg__msg__auto_aim
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__msg__auto_aim

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class AutoAim(metaclass=Metaclass_AutoAim):
    """Message class 'AutoAim'."""

    __slots__ = [
        '_aim_yaw',
        '_aim_pitch',
        '_aim_p_vel',
        '_aim_y_vel',
        '_fire',
        '_tracking',
        '_vx',
        '_vy',
        '_wz',
    ]

    _fields_and_field_types = {
        'aim_yaw': 'float',
        'aim_pitch': 'float',
        'aim_p_vel': 'float',
        'aim_y_vel': 'float',
        'fire': 'uint8',
        'tracking': 'uint8',
        'vx': 'float',
        'vy': 'float',
        'wz': 'float',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('float'),  # noqa: E501
        rosidl_parser.definition.BasicType('float'),  # noqa: E501
        rosidl_parser.definition.BasicType('float'),  # noqa: E501
        rosidl_parser.definition.BasicType('float'),  # noqa: E501
        rosidl_parser.definition.BasicType('uint8'),  # noqa: E501
        rosidl_parser.definition.BasicType('uint8'),  # noqa: E501
        rosidl_parser.definition.BasicType('float'),  # noqa: E501
        rosidl_parser.definition.BasicType('float'),  # noqa: E501
        rosidl_parser.definition.BasicType('float'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.aim_yaw = kwargs.get('aim_yaw', float())
        self.aim_pitch = kwargs.get('aim_pitch', float())
        self.aim_p_vel = kwargs.get('aim_p_vel', float())
        self.aim_y_vel = kwargs.get('aim_y_vel', float())
        self.fire = kwargs.get('fire', int())
        self.tracking = kwargs.get('tracking', int())
        self.vx = kwargs.get('vx', float())
        self.vy = kwargs.get('vy', float())
        self.wz = kwargs.get('wz', float())

    def __repr__(self):
        typename = self.__class__.__module__.split('.')
        typename.pop()
        typename.append(self.__class__.__name__)
        args = []
        for s, t in zip(self.__slots__, self.SLOT_TYPES):
            field = getattr(self, s)
            fieldstr = repr(field)
            # We use Python array type for fields that can be directly stored
            # in them, and "normal" sequences for everything else.  If it is
            # a type that we store in an array, strip off the 'array' portion.
            if (
                isinstance(t, rosidl_parser.definition.AbstractSequence) and
                isinstance(t.value_type, rosidl_parser.definition.BasicType) and
                t.value_type.typename in ['float', 'double', 'int8', 'uint8', 'int16', 'uint16', 'int32', 'uint32', 'int64', 'uint64']
            ):
                if len(field) == 0:
                    fieldstr = '[]'
                else:
                    assert fieldstr.startswith('array(')
                    prefix = "array('X', "
                    suffix = ')'
                    fieldstr = fieldstr[len(prefix):-len(suffix)]
            args.append(s[1:] + '=' + fieldstr)
        return '%s(%s)' % ('.'.join(typename), ', '.join(args))

    def __eq__(self, other):
        if not isinstance(other, self.__class__):
            return False
        if self.aim_yaw != other.aim_yaw:
            return False
        if self.aim_pitch != other.aim_pitch:
            return False
        if self.aim_p_vel != other.aim_p_vel:
            return False
        if self.aim_y_vel != other.aim_y_vel:
            return False
        if self.fire != other.fire:
            return False
        if self.tracking != other.tracking:
            return False
        if self.vx != other.vx:
            return False
        if self.vy != other.vy:
            return False
        if self.wz != other.wz:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def aim_yaw(self):
        """Message field 'aim_yaw'."""
        return self._aim_yaw

    @aim_yaw.setter
    def aim_yaw(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'aim_yaw' field must be of type 'float'"
            assert not (value < -3.402823466e+38 or value > 3.402823466e+38) or math.isinf(value), \
                "The 'aim_yaw' field must be a float in [-3.402823466e+38, 3.402823466e+38]"
        self._aim_yaw = value

    @builtins.property
    def aim_pitch(self):
        """Message field 'aim_pitch'."""
        return self._aim_pitch

    @aim_pitch.setter
    def aim_pitch(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'aim_pitch' field must be of type 'float'"
            assert not (value < -3.402823466e+38 or value > 3.402823466e+38) or math.isinf(value), \
                "The 'aim_pitch' field must be a float in [-3.402823466e+38, 3.402823466e+38]"
        self._aim_pitch = value

    @builtins.property
    def aim_p_vel(self):
        """Message field 'aim_p_vel'."""
        return self._aim_p_vel

    @aim_p_vel.setter
    def aim_p_vel(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'aim_p_vel' field must be of type 'float'"
            assert not (value < -3.402823466e+38 or value > 3.402823466e+38) or math.isinf(value), \
                "The 'aim_p_vel' field must be a float in [-3.402823466e+38, 3.402823466e+38]"
        self._aim_p_vel = value

    @builtins.property
    def aim_y_vel(self):
        """Message field 'aim_y_vel'."""
        return self._aim_y_vel

    @aim_y_vel.setter
    def aim_y_vel(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'aim_y_vel' field must be of type 'float'"
            assert not (value < -3.402823466e+38 or value > 3.402823466e+38) or math.isinf(value), \
                "The 'aim_y_vel' field must be a float in [-3.402823466e+38, 3.402823466e+38]"
        self._aim_y_vel = value

    @builtins.property
    def fire(self):
        """Message field 'fire'."""
        return self._fire

    @fire.setter
    def fire(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'fire' field must be of type 'int'"
            assert value >= 0 and value < 256, \
                "The 'fire' field must be an unsigned integer in [0, 255]"
        self._fire = value

    @builtins.property
    def tracking(self):
        """Message field 'tracking'."""
        return self._tracking

    @tracking.setter
    def tracking(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'tracking' field must be of type 'int'"
            assert value >= 0 and value < 256, \
                "The 'tracking' field must be an unsigned integer in [0, 255]"
        self._tracking = value

    @builtins.property
    def vx(self):
        """Message field 'vx'."""
        return self._vx

    @vx.setter
    def vx(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'vx' field must be of type 'float'"
            assert not (value < -3.402823466e+38 or value > 3.402823466e+38) or math.isinf(value), \
                "The 'vx' field must be a float in [-3.402823466e+38, 3.402823466e+38]"
        self._vx = value

    @builtins.property
    def vy(self):
        """Message field 'vy'."""
        return self._vy

    @vy.setter
    def vy(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'vy' field must be of type 'float'"
            assert not (value < -3.402823466e+38 or value > 3.402823466e+38) or math.isinf(value), \
                "The 'vy' field must be a float in [-3.402823466e+38, 3.402823466e+38]"
        self._vy = value

    @builtins.property
    def wz(self):
        """Message field 'wz'."""
        return self._wz

    @wz.setter
    def wz(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'wz' field must be of type 'float'"
            assert not (value < -3.402823466e+38 or value > 3.402823466e+38) or math.isinf(value), \
                "The 'wz' field must be a float in [-3.402823466e+38, 3.402823466e+38]"
        self._wz = value
