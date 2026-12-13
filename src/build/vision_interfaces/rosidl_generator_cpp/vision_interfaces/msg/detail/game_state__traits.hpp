// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from vision_interfaces:msg/GameState.idl
// generated code does not contain a copyright notice

#ifndef VISION_INTERFACES__MSG__DETAIL__GAME_STATE__TRAITS_HPP_
#define VISION_INTERFACES__MSG__DETAIL__GAME_STATE__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "vision_interfaces/msg/detail/game_state__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace vision_interfaces
{

namespace msg
{

inline void to_flow_style_yaml(
  const GameState & msg,
  std::ostream & out)
{
  out << "{";
  // member: current_robot_quantity
  {
    out << "current_robot_quantity: ";
    rosidl_generator_traits::value_to_yaml(msg.current_robot_quantity, out);
    out << ", ";
  }

  // member: blood_warn_state
  {
    out << "blood_warn_state: ";
    rosidl_generator_traits::value_to_yaml(msg.blood_warn_state, out);
    out << ", ";
  }

  // member: game_process
  {
    out << "game_process: ";
    rosidl_generator_traits::value_to_yaml(msg.game_process, out);
    out << ", ";
  }

  // member: current_state_left_time
  {
    out << "current_state_left_time: ";
    rosidl_generator_traits::value_to_yaml(msg.current_state_left_time, out);
    out << ", ";
  }

  // member: is_success_ourpreempt
  {
    out << "is_success_ourpreempt: ";
    rosidl_generator_traits::value_to_yaml(msg.is_success_ourpreempt, out);
    out << ", ";
  }

  // member: is_success_enemypreempt
  {
    out << "is_success_enemypreempt: ";
    rosidl_generator_traits::value_to_yaml(msg.is_success_enemypreempt, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const GameState & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: current_robot_quantity
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "current_robot_quantity: ";
    rosidl_generator_traits::value_to_yaml(msg.current_robot_quantity, out);
    out << "\n";
  }

  // member: blood_warn_state
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "blood_warn_state: ";
    rosidl_generator_traits::value_to_yaml(msg.blood_warn_state, out);
    out << "\n";
  }

  // member: game_process
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "game_process: ";
    rosidl_generator_traits::value_to_yaml(msg.game_process, out);
    out << "\n";
  }

  // member: current_state_left_time
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "current_state_left_time: ";
    rosidl_generator_traits::value_to_yaml(msg.current_state_left_time, out);
    out << "\n";
  }

  // member: is_success_ourpreempt
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "is_success_ourpreempt: ";
    rosidl_generator_traits::value_to_yaml(msg.is_success_ourpreempt, out);
    out << "\n";
  }

  // member: is_success_enemypreempt
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "is_success_enemypreempt: ";
    rosidl_generator_traits::value_to_yaml(msg.is_success_enemypreempt, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const GameState & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace msg

}  // namespace vision_interfaces

namespace rosidl_generator_traits
{

[[deprecated("use vision_interfaces::msg::to_block_style_yaml() instead")]]
inline void to_yaml(
  const vision_interfaces::msg::GameState & msg,
  std::ostream & out, size_t indentation = 0)
{
  vision_interfaces::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use vision_interfaces::msg::to_yaml() instead")]]
inline std::string to_yaml(const vision_interfaces::msg::GameState & msg)
{
  return vision_interfaces::msg::to_yaml(msg);
}

template<>
inline const char * data_type<vision_interfaces::msg::GameState>()
{
  return "vision_interfaces::msg::GameState";
}

template<>
inline const char * name<vision_interfaces::msg::GameState>()
{
  return "vision_interfaces/msg/GameState";
}

template<>
struct has_fixed_size<vision_interfaces::msg::GameState>
  : std::integral_constant<bool, true> {};

template<>
struct has_bounded_size<vision_interfaces::msg::GameState>
  : std::integral_constant<bool, true> {};

template<>
struct is_message<vision_interfaces::msg::GameState>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // VISION_INTERFACES__MSG__DETAIL__GAME_STATE__TRAITS_HPP_
