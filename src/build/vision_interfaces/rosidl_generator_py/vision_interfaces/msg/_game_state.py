# generated from rosidl_generator_py/resource/_idl.py.em
# with input from vision_interfaces:msg/GameState.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import math  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_GameState(type):
    """Metaclass of message 'GameState'."""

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
                'vision_interfaces.msg.GameState')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__msg__game_state
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__msg__game_state
            cls._CONVERT_TO_PY = module.convert_to_py_msg__msg__game_state
            cls._TYPE_SUPPORT = module.type_support_msg__msg__game_state
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__msg__game_state

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class GameState(metaclass=Metaclass_GameState):
    """Message class 'GameState'."""

    __slots__ = [
        '_current_robot_quantity',
        '_blood_warn_state',
        '_game_process',
        '_current_state_left_time',
        '_is_success_ourpreempt',
        '_is_success_enemypreempt',
    ]

    _fields_and_field_types = {
        'current_robot_quantity': 'int32',
        'blood_warn_state': 'int32',
        'game_process': 'int32',
        'current_state_left_time': 'float',
        'is_success_ourpreempt': 'uint8',
        'is_success_enemypreempt': 'uint8',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('float'),  # noqa: E501
        rosidl_parser.definition.BasicType('uint8'),  # noqa: E501
        rosidl_parser.definition.BasicType('uint8'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.current_robot_quantity = kwargs.get('current_robot_quantity', int())
        self.blood_warn_state = kwargs.get('blood_warn_state', int())
        self.game_process = kwargs.get('game_process', int())
        self.current_state_left_time = kwargs.get('current_state_left_time', float())
        self.is_success_ourpreempt = kwargs.get('is_success_ourpreempt', int())
        self.is_success_enemypreempt = kwargs.get('is_success_enemypreempt', int())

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
        if self.current_robot_quantity != other.current_robot_quantity:
            return False
        if self.blood_warn_state != other.blood_warn_state:
            return False
        if self.game_process != other.game_process:
            return False
        if self.current_state_left_time != other.current_state_left_time:
            return False
        if self.is_success_ourpreempt != other.is_success_ourpreempt:
            return False
        if self.is_success_enemypreempt != other.is_success_enemypreempt:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def current_robot_quantity(self):
        """Message field 'current_robot_quantity'."""
        return self._current_robot_quantity

    @current_robot_quantity.setter
    def current_robot_quantity(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'current_robot_quantity' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'current_robot_quantity' field must be an integer in [-2147483648, 2147483647]"
        self._current_robot_quantity = value

    @builtins.property
    def blood_warn_state(self):
        """Message field 'blood_warn_state'."""
        return self._blood_warn_state

    @blood_warn_state.setter
    def blood_warn_state(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'blood_warn_state' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'blood_warn_state' field must be an integer in [-2147483648, 2147483647]"
        self._blood_warn_state = value

    @builtins.property
    def game_process(self):
        """Message field 'game_process'."""
        return self._game_process

    @game_process.setter
    def game_process(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'game_process' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'game_process' field must be an integer in [-2147483648, 2147483647]"
        self._game_process = value

    @builtins.property
    def current_state_left_time(self):
        """Message field 'current_state_left_time'."""
        return self._current_state_left_time

    @current_state_left_time.setter
    def current_state_left_time(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'current_state_left_time' field must be of type 'float'"
            assert not (value < -3.402823466e+38 or value > 3.402823466e+38) or math.isinf(value), \
                "The 'current_state_left_time' field must be a float in [-3.402823466e+38, 3.402823466e+38]"
        self._current_state_left_time = value

    @builtins.property
    def is_success_ourpreempt(self):
        """Message field 'is_success_ourpreempt'."""
        return self._is_success_ourpreempt

    @is_success_ourpreempt.setter
    def is_success_ourpreempt(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'is_success_ourpreempt' field must be of type 'int'"
            assert value >= 0 and value < 256, \
                "The 'is_success_ourpreempt' field must be an unsigned integer in [0, 255]"
        self._is_success_ourpreempt = value

    @builtins.property
    def is_success_enemypreempt(self):
        """Message field 'is_success_enemypreempt'."""
        return self._is_success_enemypreempt

    @is_success_enemypreempt.setter
    def is_success_enemypreempt(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'is_success_enemypreempt' field must be of type 'int'"
            assert value >= 0 and value < 256, \
                "The 'is_success_enemypreempt' field must be an unsigned integer in [0, 255]"
        self._is_success_enemypreempt = value
